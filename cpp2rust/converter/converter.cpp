// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/converter.h"

#include <clang/AST/APValue.h>
#include <clang/AST/CXXInheritance.h>
#include <clang/AST/IgnoreExpr.h>
#include <clang/AST/ParentMapContext.h>
#include <clang/AST/RecordLayout.h>
#include <clang/Basic/LangOptions.h>
#include <clang/Basic/SourceManager.h>
#include <clang/Basic/Version.h>
#include <clang/Sema/Template.h>
#include <llvm/ADT/DenseMap.h>
#include <llvm/ADT/StringExtras.h>
#include <llvm/ADT/StringSwitch.h>
#include <llvm/Support/ConvertUTF.h>
#include <llvm/Support/ErrorHandling.h>
#include <llvm/Support/Path.h>
#include <llvm/Support/Regex.h>

#include <algorithm>
#include <format>
#include <functional>
#include <map>
#include <ranges>
#include <set>
#include <utility>

#include "compiler.h"
#include "converter/allocation.h"
#include "converter/call_chains.h"
#include "converter/cast_targets.h"
#include "converter/complex_numbers.h"
#include "converter/constant_table.h"
#include "converter/converter_lib.h"
#include "converter/coroutines.h"
#include "converter/exception_specifications.h"
#include "converter/exceptions.h"
#include "converter/foreign_records.h"
#include "converter/function_aliases.h"
#include "converter/jumps.h"
#include "converter/lex.h"
#include "converter/library_uses.h"
#include "converter/mapper.h"
#include "converter/models/boxed_vars.h"
#include "converter/printer.h"
#include "converter/returned_variables.h"
#include "converter/rules/decls.h"
#include "converter/rules/registry.h"
#include "converter/symbols.h"
#include "converter/threads.h"
#include "converter/variable_arrays.h"
#include "translated_headers.h"

namespace cpp2rust {
std::unordered_map<std::string, std::string> Converter::inner_structs_;
std::unordered_set<std::string> Converter::decl_ids_;
std::string Converter::foreign_functions_;
std::unordered_set<std::string> Converter::globals_;
std::vector<std::string> Converter::global_inits_;
std::vector<std::string> Converter::constant_inits_;
std::multimap<uint64_t, std::string> Converter::early_inits_;
std::multimap<uint64_t, std::string> Converter::final_calls_;
std::unordered_map<std::string, std::vector<std::string>>
    Converter::global_references_;
Converter::RecordIndex Converter::record_decls_;
std::map<std::string, Converter::DeferredBlock> Converter::deferred_impls_;
std::map<std::string, std::map<std::string, size_t>> Converter::overloads_;
std::map<std::string, std::map<std::string, const RecordTrait *>>
    Converter::declared_record_traits_;
std::set<std::pair<std::string, std::string>>
    Converter::converted_record_traits_;

size_t Converter::max_record_depth_ = 0;

void Converter::EmitFilePreamble() {
  // The body of an unsafe fn is an unsafe context, as in Rust 2021.
  StrCat(R"(#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Write, Seek};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
)");
}

void Converter::EmitDeferredBlock(const DeferredBlock &block,
                                  std::string &out) {
  out += block.header;
  out += " {\n";
  out += block.body;
  out += "}\n";
}

// The compiler follows the types of the fields of a class, e.g., to find out
// whether it implements a trait, but not further than a limit, which a class
// with many nested bases or members exceeds, such as an index sequence that
// inherits from the one that is one element longer.
void Converter::EmitRecursionLimit(std::string &out) {
  constexpr size_t kDefaultLimit = 128;
  constexpr size_t kStepsPerRecord = 4;
  size_t steps = kStepsPerRecord * max_record_depth_;
  if (steps > kDefaultLimit) {
    out.insert(0, std::format("#![recursion_limit = \"{}\"]\n",
                              kDefaultLimit + steps));
  }
}

size_t Converter::GetRecordDepth(const clang::RecordDecl *decl) {
  static std::unordered_map<std::string, size_t> depths;
  auto name = GetRecordName(decl);
  if (auto it = depths.find(name); it != depths.end()) {
    return it->second;
  }
  size_t depth = 0;
  for (auto *field : GetAllFields(decl)) {
    auto *record = ctx_.getBaseElementType(field->getType())->getAsRecordDecl();
    if (record && record->getDefinition()) {
      depth = std::max(depth, GetRecordDepth(record->getDefinition()));
    }
  }
  return depths[name] = depth + 1;
}

void Converter::EmitDeferredImpls(std::string &out) {
  out += foreign_functions_;
  for (const auto &[header, impl] : deferred_impls_) {
    EmitDeferredBlock(impl, out);
  }
}

Converter::DeferredBlock &Converter::DeferredImpl(std::string header) {
  auto [it, inserted] = deferred_impls_.try_emplace(header);
  if (inserted) {
    it->second.header = std::move(header);
  }
  return it->second;
}

void Converter::EmitUndefinedRecordTraits(Model model, std::string &out) {
  bool is_unsafe = model == Model::kUnsafe;
  for (const auto &[record, traits] : declared_record_traits_) {
    for (const auto &[name, trait] : traits) {
      if (converted_record_traits_.contains({record, name})) {
        continue;
      }
      const auto &spelling = is_unsafe ? trait->unsafe : trait->refcount;
      out += std::format(
          "impl {} for {} {{ {} {{ unreachable!(\"{}::{} is never defined\") "
          "}} }}\n",
          trait->name, record, spelling.signature, record, trait->method);
    }
  }
}

void Converter::DeclareRecordTraits(const clang::CXXRecordDecl *decl) {
  auto &traits = declared_record_traits_[GetRecordName(decl)];
  for (auto *method : decl->methods()) {
    if (auto *trait = GetRecordTrait(method);
        trait && !IsDerivedCopyOrMove(method)) {
      traits.emplace(trait->name, trait);
    }
  }
  if (traits.contains(kCopyAssignable.name) &&
      !decl->hasUserDeclaredMoveAssignment()) {
    traits.emplace(kMoveAssignable.name, &kMoveAssignable);
  }
}

std::string Converter::ForceGlobalInit(const clang::VarDecl *decl) {
  auto name = GetNamedDeclAsString(decl);
  return UsesThreads() || IsLargeStatic(decl)
             ? GetLazyStatic(name, decl) + ";"
             : std::format("std::cell::LazyCell::force(&*&raw const {});",
                           name);
}

std::string Converter::GetGlobalObject(const clang::VarDecl *decl) {
  return std::format("(*{})", GetLazyStatic(GetNamedDeclAsString(decl), decl));
}

bool Converter::InitRefersToItself(const clang::VarDecl *decl) {
  if (!decl->hasInit() || decl->getType()->isReferenceType() ||
      IsThreadLocal(decl)) {
    return false;
  }
  auto name = GetNamedDeclAsString(decl);
  std::vector<std::string> pending;
  // A function that a static variable of it is initialized with isn't called
  // again meanwhile.
  bool in_functions =
      !decl->isStaticLocal() && !HasConstantEvaluatedInit(ctx_, decl);
  global_dependencies_.ForEach(decl->getInit(), in_functions,
                               [&](const clang::VarDecl *var) {
                                 pending.push_back(GetNamedDeclAsString(var));
                               });
  // The functions that compute a constant may take the addresses of variables.
  if (ctx_.getLangOpts().CPlusPlus && HasConstantEvaluatedInit(ctx_, decl)) {
    if (const auto *value = decl->evaluateValue()) {
      ForEachAddressedVar(*value, [&](const clang::VarDecl *var) {
        pending.push_back(GetNamedDeclAsString(var));
      });
    }
  }
  global_references_[name] = pending;
  std::unordered_set<std::string> seen;
  while (!pending.empty()) {
    auto next = std::move(pending.back());
    pending.pop_back();
    if (next == name) {
      return true;
    }
    if (auto it = global_references_.find(next);
        it != global_references_.end() && seen.insert(next).second) {
      llvm::append_range(pending, it->second);
    }
  }
  return false;
}

std::string Converter::ConvertStaticStorage(const clang::VarDecl *decl) {
  if (ConstructsStaticInPlace(decl)) {
    return std::format("Box::new({})", PlacementStorageValue(decl->getType()));
  }
  return decl->getType()->isArrayType() ? ConvertVarDefaultInit(decl)
                                        : ConvertVarZeroInit(decl);
}

void Converter::ConvertSelfReferentialGlobal(clang::VarDecl *decl) {
  {
    ScopedValue later(stores_global_later_, true);
    ConvertGlobalVarDecl(decl);
  }
  bool constant = HasConstantEvaluatedInit(ctx_, decl);
  if (self_referential_statics_.contains(decl)) {
    return;
  }
  auto name = "__init_" + GetNamedDeclAsString(decl);
  auto body = ConvertSelfReferentialInit(decl);
  StrCat(std::format("{} fn {}() {{ {} }}", keyword_unsafe_, name, body));
  (constant ? constant_inits_ : global_inits_).push_back(name + "();");
}

std::string Converter::ConvertSelfReferentialInit(clang::VarDecl *decl) {
  auto *init = decl->getInit();
  bool constant = HasConstantEvaluatedInit(ctx_, decl);
  std::string body;
  {
    Buffer buf(*this);
    ScopedValue is_constant(constant_evaluated_, constant);
    ScopedValue extending(extending_decl_, decl);
    auto receiver = GetPlacementReceiver(GetGlobalObject(decl));
    auto *list = clang::dyn_cast<clang::InitListExpr>(init->IgnoreImplicit());
    if (list && !list->isTransparent() &&
        (decl->getType()->isArrayType() ||
         (decl->getType()->isRecordType() &&
          IsUserDefinedDecl(decl->getType()->getAsRecordDecl()) &&
          !decl->getType()->isUnionType()))) {
      ConvertInitListIntoStorage(list, std::format("({})", receiver));
    } else {
      ConvertFullExpression([&] {
        BuildOrWriteIntoStorage(decl->getType().getUnqualifiedType(), init,
                                receiver);
      });
    }
    StrCat(token::kSemiColon);
    body = std::move(buf).str();
  }
  return body;
}

bool Converter::HasStaticGuard(const clang::VarDecl *decl) const {
  auto *init = decl->getInit();
  return init && !HasConstantEvaluatedInit(ctx_, decl) &&
         (self_referential_statics_.contains(decl) || UsesFunctionState(init) ||
          (CatchesExceptions() && sema_->canThrow(init) != clang::CT_Cannot));
}

void Converter::ConvertStaticGuard(const clang::VarDecl *decl) {
  auto guard = std::format("static {}_guard: libcc2rs::StaticGuard = "
                           "libcc2rs::StaticGuard::new();",
                           GetNamedDeclAsString(decl));
  StrCat(IsThreadLocal(decl) ? std::format("thread_local!({});", guard)
                             : guard);
}

std::string Converter::GetStaticType(const clang::VarDecl *decl) {
  if (ConstructsStaticInPlace(decl)) {
    return StaticPlaceType(decl->getType());
  }
  Buffer buf(*this);
  Convert(GetConvertedVarType(decl));
  return std::move(buf).str();
}

void Converter::ConvertStaticValue(clang::VarDecl *decl) {
  HoistMaterializedTempBindings hoist_temps(*this, /*as_block=*/true);
  ScopedValue extending(extending_decl_, decl);
  std::string declarations;
  ScopedValue scope(full_expression_temporaries_, &declarations);
  std::string value;
  {
    Buffer buf(*this);
    if (ConstructsStaticInPlace(decl)) {
      ConvertStaticInPlace(decl);
    } else {
      ConvertVarInit(decl->getType(), decl->getInit());
    }
    value = std::move(buf).str();
  }
  StrCat(declarations.empty() ? value
                              : std::format("{{ {}{} }}", declarations, value));
}

void Converter::ConvertStaticLocalInit(clang::VarDecl *decl) {
  bool registers_destructor = NeedsStaticDestructor(decl);
  if (!decl->hasInit() ||
      (HasConstantEvaluatedInit(ctx_, decl) && !registers_destructor)) {
    return;
  }
  auto name = GetNamedDeclAsString(decl);
  if (!HasStaticGuard(decl)) {
    StrCat(ForceGlobalInit(decl));
    return;
  }
  std::string body;
  if (self_referential_statics_.contains(decl)) {
    body = ConvertSelfReferentialInit(decl);
    if (registers_destructor) {
      body += std::format("libcc2rs::register_{}_destructor(|| {});",
                          IsThreadLocal(decl) ? "thread" : "static",
                          StaticDestructorCall(name, decl));
    }
  } else {
    auto type = GetStaticType(decl);
    std::string value;
    {
      Buffer buf(*this);
      ConvertStaticValue(decl);
      value = std::move(buf).str();
    }
    body = std::format(
        "let __static: {} = {}; libcc2rs::put_static_value(__static); {}", type,
        value, ForceGlobalInit(decl));
  }
  StrCat(std::format("{}_guard{}{}(|| {} {{ {} }}){};", name,
                     IsThreadLocal(decl) ? ".with(|__guard| __guard." : ".",
                     *keyword_unsafe_ ? "init_unsafe" : "init", keyword_unsafe_,
                     body, IsThreadLocal(decl) ? ")" : ""));
}

std::string_view
Converter::GetLazyStaticType(const clang::VarDecl *decl) const {
  if (IsThreadLocal(decl)) {
    return "libcc2rs::LazyThreadLocal";
  }
  if (decl && IsLargeStatic(decl)) {
    return "libcc2rs::LargeStatic";
  }
  return UsesThreads() || (decl && IsConstantTable(decl))
             ? "libcc2rs::LazyStatic"
             : "std::cell::LazyCell";
}

// The functions that make and return such an object would need more than the
// stack has. The files that declare it only know its type.
bool Converter::IsLargeStatic(const clang::VarDecl *decl) const {
  auto type = decl->getType();
  auto *record = type->getAsRecordDecl();
  return EmitsReprCForRecords() && IsGlobalVar(decl) && !IsThreadLocal(decl) &&
         !type->isReferenceType() && !type->isIncompleteType() &&
         !type->isDependentType() &&
         (type->isConstantArrayType() || GetStdArray(type) ||
          (record && IsUserDefinedDecl(record))) &&
         ctx_.getTypeSizeInChars(type).getQuantity() >= kLargeObject &&
         !IsConstantTable(decl) && !HasFlexibleInit(decl) &&
         !(decl->isStaticLocal() && HasStaticGuard(decl));
}

// The type of the elements of an array that aren't arrays.
static clang::QualType GetInnermostElement(const clang::ASTContext &ctx,
                                           clang::QualType type) {
  type = ctx.getBaseElementType(type).getUnqualifiedType();
  auto array = GetStdArray(type);
  return array ? GetInnermostElement(ctx, array->first) : type;
}

// Whether the bytes of a zero-initialized object of the type are zeros.
static bool IsZeroedMemory(const clang::ASTContext &ctx, clang::QualType type) {
  type = GetInnermostElement(ctx, type);
  if (type->isArithmeticType() || type->isEnumeralType() ||
      type->isAnyPointerType()) {
    return true;
  }
  auto *record = type->getAsRecordDecl();
  if (!record || !IsUserDefinedDecl(record)) {
    return false;
  }
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(record);
  return (!cxx || (!cxx->isLambda() && !cxx->isDynamicClass() &&
                   llvm::all_of(cxx->bases(),
                                [&](const auto &base) {
                                  return IsZeroedMemory(ctx, base.getType());
                                }))) &&
         llvm::all_of(record->fields(), [&](const auto *field) {
           return IsZeroedMemory(ctx, field->getType());
         });
}

// Initializes the zeroed memory of a large static object, which __p points to.
void Converter::InitializeLargeStatic(clang::VarDecl *decl) {
  auto type = decl->getType().getUnqualifiedType();
  auto *init = is_undefined_ ? nullptr : decl->getInit();
  auto *construct = clang::dyn_cast_or_null<clang::CXXConstructExpr>(
      init ? init->IgnoreImplicit() : nullptr);
  auto element = GetInnermostElement(ctx_, type);
  bool is_later = stores_global_later_;
  bool is_zeroed = IsZeroedMemory(ctx_, type);
  bool is_default = is_later || !init ||
                    clang::isa<clang::ImplicitValueInitExpr>(init) ||
                    (construct && construct->getNumArgs() == 0 &&
                     (construct->getConstructor()->isTrivial() ||
                      (GetStdArray(type) && !element->isRecordType())));
  if (is_default && is_zeroed) {
    return;
  }
  auto fill = [&](const std::string &value) {
    StrCat(std::format("let __first = __p.cast::<{0}>(); for __i in 0..{1} {{ "
                       "__first.add(__i).write({2}); }}",
                       GetUnboxedTypeAsString(element),
                       ctx_.getTypeSizeInChars(type).getQuantity() /
                           ctx_.getTypeSizeInChars(element).getQuantity(),
                       value));
  };
  auto zero = std::format("<{} as ZeroInitialization>::zero_init()",
                          GetUnboxedTypeAsString(element));
  bool is_array = type->isArrayType() || GetStdArray(type);
  if (is_array && (is_later || is_undefined_)) {
    fill(zero);
    return;
  }
  ScopedValue constant(constant_evaluated_,
                       init && HasConstantEvaluatedInit(ctx_, decl));
  if (construct && BuildsInStorage(construct)) {
    if (is_array && !is_zeroed) {
      fill(zero);
    } else if (!is_zeroed) {
      StrCat(std::format("__p.write({});", zero));
    }
    if (type->isArrayType()) {
      ConvertArrayConstructIntoStorage(construct, type, "__p");
    } else {
      ConvertInFullExpression([&] { ConvertIntoStorage(construct, "__p"); });
    }
    StrCat(token::kSemiColon);
    return;
  }
  if (auto *list =
          init ? clang::dyn_cast<clang::InitListExpr>(init->IgnoreImplicit())
               : nullptr;
      list && !is_later && !list->isTransparent() && !type->isUnionType() &&
      !GetStdArray(type)) {
    if (is_array && !is_zeroed) {
      fill(zero);
    }
    ConvertInFullExpression([&] { ConvertInitListIntoStorage(list, "__p"); });
    StrCat(token::kSemiColon);
    return;
  }
  if (is_array && (!init || construct)) {
    fill(GetDefaultAsString(element));
    return;
  }
  StrCat("__p.write(");
  ConvertVarDeclInitializer(decl);
  StrCat(");");
}

std::string Converter::GetLazyStatic(std::string_view name,
                                     const clang::VarDecl *decl) {
  // It may be a constant table in another file.
  bool is_unknown = decl && decl->getType()->isArrayType() &&
                    !decl->getDefinition() && !IsThreadLocal(decl);
  auto type = GetLazyStaticType(decl);
  auto value =
      is_unknown ? std::format("libcc2rs::get_lazy(&raw mut {})", name)
      : type != "std::cell::LazyCell"
          ? std::format("{}::get(&raw mut {})", type, name)
          : std::format("std::cell::LazyCell::force_mut(&mut *&raw mut {})",
                        name);
  if (decl && HasFlexibleInit(decl)) {
    return std::format("&mut *(*{}).value", value);
  }
  if (decl && GetStorageAlignment(decl)) {
    return std::format("&mut (*{}).value", value);
  }
  return decl && ConstructsStaticInPlace(decl) ? "&mut **" + value : value;
}

bool Converter::HasFlexibleInit(const clang::VarDecl *decl) const {
  if (!EmitsReprCForRecords() || !IsGlobalVar(decl)) {
    return false;
  }
  const auto *definition = decl->getDefinition();
  auto *record = decl->getType()->getAsRecordDecl();
  return definition && record && record->hasFlexibleArrayMember() &&
         definition->hasFlexibleArrayInit(ctx_);
}

std::string Converter::GetFlexibleStorage(std::string_view type,
                                          const clang::VarDecl *decl) {
  auto size = ctx_.getTypeSizeInChars(decl->getType()).getQuantity() +
              decl->getFlexibleArrayInitChars(ctx_).getQuantity();
  return std::format("libcc2rs::WithFlexibleArray<{}, {}>", type, size);
}

std::optional<uint64_t>
Converter::GetStorageAlignment(const clang::VarDecl *decl) {
  if (!EmitsReprCForRecords() || HasFlexibleInit(decl) ||
      (IsGlobalVar(decl)
           ? !LazyStaticInit() || ConstructsStaticInPlace(decl)
           : !decl->getType()->isArrayType() &&
                 ConstructsVarInPlace(const_cast<clang::VarDecl *>(decl)))) {
    return std::nullopt;
  }
  return GetExtraAlignment(decl);
}

std::string Converter::GetVarPlace(const clang::VarDecl *decl) {
  return GetNamedDeclAsString(decl) +
         (GetStorageAlignment(decl) ? ".value" : "");
}

bool Converter::ConstructsStaticInPlace(const clang::VarDecl *decl) const {
  return IsGlobalVar(decl) && MayHoldOwnAddress(decl->getType()) &&
         !IsLargeStatic(decl);
}

std::string Converter::StaticPlaceType(clang::QualType type) {
  return std::format("Box<{}>", PlacementStorageType(type));
}

void Converter::ConvertStaticInPlace(clang::VarDecl *decl) {
  auto type = decl->getType();
  auto *init = decl->getInit();
  auto *placement =
      init ? GetTemporaryPlacementInitializer(ctx_, init, type) : nullptr;
  if (placement) {
    ConstructStaticInPlace(type, placement);
  } else {
    StrCat("Box::new");
    PushParen paren(*this);
    if (init) {
      ConvertVarInit(type, init);
    } else {
      StrCat(ConvertVarDefaultInit(decl));
    }
  }
}

void Converter::ConstructStaticInPlace(clang::QualType type,
                                       const clang::Expr *placement) {
  PushBrace brace(*this);
  StrCat(std::format("let mut __v: {} = Box::new({});", StaticPlaceType(type),
                     PlacementStorageValue(type)));
  ConstructInPlace(const_cast<clang::Expr *>(placement),
                   GetPlacementReceiver("*__v"));
  StrCat("__v");
}

void Converter::EmitGlobalInits(Model model, std::string &out) {
  out += model == Model::kUnsafe ? "pub unsafe fn __cpp2rust_init_globals() {\n"
                                 : "pub fn __cpp2rust_init_globals() {\n";
  auto emit = [&](const std::string &line) {
    out += line;
    out += '\n';
  };
  llvm::for_each(llvm::make_second_range(final_calls_), emit);
  llvm::for_each(constant_inits_, emit);
  llvm::for_each(llvm::make_second_range(early_inits_), emit);
  llvm::for_each(global_inits_, emit);
  out += "}\n";
}

void Converter::EmitOpaqueRecords(Model model, std::string &out) {
  record_decls_.ForEachUndefined([&](const std::string &name) {
    if (model == Model::kRefCount) {
      out += "#[derive(Clone, Copy, Default, ByteRepr, VaArg, FnPtrArg, "
             "ZeroInitialization, Destructible, TriviallyDestructible)]";
      out += "#[byte_size(1)]";
    } else {
      out += "#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, "
             "TriviallyDestructible)]";
    }
    out += "pub struct ";
    out += name;
    out += ";\n";
  });
}

bool Converter::IsUnusedLibraryDecl(const clang::Decl *decl) {
  if (!LibraryUses::IsCandidate(decl)) {
    return false;
  }
  if (!library_uses_) {
    library_uses_ = std::make_shared<LibraryUses>(ctx_);
  }
  return library_uses_->IsUnused(decl);
}

bool Converter::TraverseStmt(clang::Stmt *stmt) {
  auto loc = stmt ? stmt->getBeginLoc() : clang::SourceLocation();
  ScopedValue push_loc(curr_loc_, loc.isValid() ? loc : curr_loc_);
  return RecursiveASTVisitor::TraverseStmt(stmt);
}

bool Converter::TraverseDecl(clang::Decl *decl) {
  if (llvm::isa_and_nonnull<clang::ClassTemplatePartialSpecializationDecl>(
          decl)) {
    return ForEachHiddenSpecialization(decl, [&](clang::Decl *spec) {
      if (!IsUnusedLibraryDecl(spec)) {
        VisitCXXRecordDecl(llvm::cast<clang::CXXRecordDecl>(spec));
      }
      return true;
    });
  }
  if (decl && IsUnusedLibraryDecl(decl)) {
    return true;
  }
  auto loc = decl ? decl->getLocation() : clang::SourceLocation();
  ScopedValue push_loc(curr_loc_, loc.isValid() ? loc : curr_loc_);
  return RecursiveASTVisitor::TraverseDecl(decl);
}

void Converter::PrintLocation(llvm::raw_ostream &os) const {
  if (curr_loc_.isValid()) {
    ctx_.getSourceManager().getExpansionLoc(curr_loc_).print(
        os, ctx_.getSourceManager());
  } else {
    os << "<unknown>";
  }
}

void Converter::WarnIfUnmapped(const clang::NamedDecl *decl) {
  if (auto *field = clang::dyn_cast<clang::FieldDecl>(decl)) {
    // The translation of a C struct, like struct tm, has the same fields.
    auto *record = field->getParent();
    auto *name = record->getTypedefNameForAnonDecl();
    if (GetBaseOfField(field) ||
        Mapper::Contains(ctx_, name ? ctx_.getTypeDeclType(name)
                                    : ctx_.getCanonicalTagType(record))) {
      return;
    }
  }
  if (IsUserDefinedDecl(decl) ||
      !unmapped_decls_.insert(decl->getCanonicalDecl()).second) {
    return;
  }
  auto &diags = ctx_.getDiagnostics();
  auto id = diags.getCustomDiagID(
      clang::DiagnosticsEngine::Warning,
      "no translation rule for %q0; the generated code will not compile");
  diags.Report(curr_loc_, id) << decl;
}

bool Converter::IsForeignType(clang::QualType type) const {
  while (type->isPointerType()) {
    type = type->getPointeeType();
  }
  if (auto *record = type->getAsRecordDecl()) {
    auto mapped = Mapper::Map(ctx_, type);
    llvm::StringRef name = mapped;
    name.consume_front("::");
    return IsForeignRecordOrMember(record) || name.starts_with("libc::");
  }
  if (auto *type_of_enum = type->getAsCanonical<clang::EnumType>()) {
    return IsForeignEnum(type_of_enum->getDecl());
  }
  if (auto *builtin = type->getAs<clang::BuiltinType>()) {
    return type->isVoidType() || type->isIntegerType() ||
           builtin->getKind() == clang::BuiltinType::Float ||
           builtin->getKind() == clang::BuiltinType::Double ||
           builtin->getKind() == clang::BuiltinType::LongDouble;
  }
  return false;
}

// Whether it isn't one that only the compiler has, like __builtin_expect.
static bool IsLibraryFunction(const clang::FunctionDecl *function) {
  auto id = function->getBuiltinID();
  return !id ||
         function->getASTContext().BuiltinInfo.isPredefinedLibFunction(id);
}

static bool TakesLongDouble(const clang::FunctionDecl *function) {
  auto is_long_double = [](clang::QualType type) {
    while (type->isPointerType()) {
      type = type->getPointeeType();
    }
    return type->isSpecificBuiltinType(clang::BuiltinType::LongDouble);
  };
  return is_long_double(function->getReturnType()) ||
         llvm::any_of(function->parameters(), [&](const auto *param) {
           return is_long_double(param->getType());
         });
}

bool Converter::IsForeignFunction(const clang::FunctionDecl *function) const {
  auto *proto = function->getType()->getAs<clang::FunctionProtoType>();
  // The unsafe model passes variadic arguments as C does.
  return proto && (!proto->isVariadic() || *keyword_unsafe_) &&
         function->isExternC() && IsLibraryFunction(function) &&
         !IsUserDefinedDecl(function) &&
         !Mapper::HasFunctionOfRuntime(function) && !function->isDefined() &&
         IsForeignResult(proto->getReturnType()) &&
         (!TakesLongDouble(function) || GetFunctionForDouble(function)) &&
         llvm::all_of(llvm::seq(function->getNumParams()),
                      [&](unsigned i) { return IsForeignParam(function, i); });
}

bool Converter::IsForeignResult(clang::QualType type) const {
  return IsForeignType(type);
}

bool Converter::IsForeignParam(const clang::FunctionDecl *function,
                               unsigned index) const {
  return IsForeignType(function->getParamDecl(index)->getType());
}

bool Converter::IsForeignEnum(const clang::EnumDecl *decl) const {
  return !IsUserDefinedDecl(decl) && !decl->isScoped() &&
         !Mapper::Contains(ctx_, ctx_.getCanonicalTagType(decl));
}

std::string Converter::GetForeignFunction(const clang::FunctionDecl *function) {
  std::string params;
  for (unsigned i = 0; i < function->getNumParams(); ++i) {
    params += std::format(
        "a{}: {}{}, ", i,
        GetUnboxedTypeAsString(
            function->getParamDecl(i)->getType().getUnqualifiedType()),
        GetForeignExtent(function, i));
  }
  if (function->isVariadic()) {
    params += "...";
  }
  auto type = function->getReturnType();
  auto name = std::format("{}_foreign", function->getName().str());
  auto *definition =
      TakesLongDouble(function) ? GetFunctionForDouble(function) : function;
  if (decl_ids_.insert(name).second) {
    foreign_functions_ +=
        std::format("::libcc2rs::foreign_function{}!({} = {}({}) -> {});\n",
                    *keyword_unsafe_ ? "_unsafe" : "", name,
                    definition->getName().str(), params,
                    function->isNoReturn() ? "!"
                    : type->isVoidType()   ? "()"
                                           : GetUnboxedTypeAsString(type));
  }
  return name;
}

void Converter::ReportUnsupported(const llvm::Twine &message) {
  auto &diags = ctx_.getDiagnostics();
  auto id = diags.getCustomDiagID(clang::DiagnosticsEngine::Error, "%0");
  diags.Report(curr_loc_, id) << message.str();
  exit(1);
}

bool Converter::VisitRecoveryExpr(clang::RecoveryExpr *expr) {
  llvm::errs() << "RecoveryExpr: ";
  expr->dump();
  exit(1);
  return false;
}

bool Converter::Convert(clang::QualType qual_type) {
  // Catch va_list before desugaring
  if (IsVaListType(qual_type)) {
    StrCat("*const VaArg");
    return false;
  }

  // glob.h has a type of its own for size_t.
  if (auto *alias = qual_type->getAs<clang::TypedefType>();
      alias && alias->getDecl()->getName() == "__size_t") {
    StrCat("usize");
    return false;
  }

  if (auto decl = qual_type->getAsRecordDecl();
      decl && (IsUserDefinedDecl(decl) || !decl->getDefinition())) {
    record_decls_.MarkReferenced(GetRecordName(decl));
    if (IsAlignedStorage(decl)) {
      aligned_storages_.insert(clang::cast<clang::CXXRecordDecl>(decl));
    }
  }

  auto mapped = Mapper::Map(*this, qual_type);
  if (!mapped.empty() && mapped != token::kIgnoreRule) {
    StrCat(mapped);
    return false;
  }

  qual_type = qual_type.getUnqualifiedType().getDesugaredType(ctx_);
  return TraverseType(qual_type);
}

std::string Converter::GetUnboxedTypeAsString(clang::QualType qual_type) {
  return ToString(qual_type);
}

std::string Converter::GetUnboxedDefaultAsString(clang::QualType qual_type) {
  return GetDefaultAsString(qual_type);
}

std::string
Converter::GetTemplateArgumentAsString(const clang::TemplateArgument &arg) {
  switch (arg.getKind()) {
  case clang::TemplateArgument::Type:
    if (IsReferenceToObject(arg.getAsType())) {
      return GetReferenceMarkerAsString(arg.getAsType());
    }
    return GetUnboxedTypeAsString(arg.getAsType());
  case clang::TemplateArgument::Integral:
    if (!arg.getIntegralType()->isBooleanType()) {
      llvm::SmallString<16> value;
      arg.getAsIntegral().toString(value);
      return std::string(value);
    }
    [[fallthrough]];
  case clang::TemplateArgument::NullPtr:
  case clang::TemplateArgument::Declaration:
  case clang::TemplateArgument::StructuralValue: {
    auto expr = GetSema().BuildExpressionFromNonTypeTemplateArgument(
        arg, clang::SourceLocation());
    assert(expr.isUsable() && "cannot build non-type template argument");
    Buffer buf(*this);
    Convert(expr.get());
    return std::move(buf).str();
  }
  default:
    assert(0 && "template parameter is not bound to a type or a value");
    return {};
  }
}

std::string Converter::ConvertPointeeType(clang::QualType ptr_type) {
  assert(!ptr_type.isNull() && ptr_type->isPointerType());
  auto pointee = ptr_type->getPointeeType();
  if (!pointee->isRecordType()) {
    return std::string(Trim(ToString(pointee)));
  }

  auto str = ToString(ptr_type);
  Unwrap(str, "*mut ", "");
  Unwrap(str, "*const ", "");
  return std::string(Trim(str));
}

bool Converter::VisitBuiltinType(clang::BuiltinType *type) {
  // That of C has the representation of a void *.
  if (type->isNullPtrType() && !ctx_.getLangOpts().CPlusPlus) {
    StrCat(GetUnboxedTypeAsString(ctx_.VoidPtrTy));
    return false;
  }
  auto mapped = Mapper::Map(*this, clang::QualType(type, 0));
  if (mapped.empty()) {
    llvm::report_fatal_error(llvm::Twine("no type rule for builtin type: ") +
                             type->getName(ctx_.getPrintingPolicy()));
  }
  StrCat(mapped);
  return false;
}

bool Converter::VisitRecordType(clang::RecordType *type) {
  auto *decl = type->getDecl();
  if (auto lambda = AsLambdaClass(clang::QualType(type, 0))) {
    if (lambda->isGenericLambda()) {
      StrCat("FnPtr<Generic>");
      return false;
    }
    auto proto = lambda->getLambdaCallOperator()
                     ->getType()
                     ->castAs<clang::FunctionProtoType>();
    StrCat(std::format("FnPtr<{}>", ConvertFunctionPointerType(proto)));
    return false;
  }

  WarnIfUnmapped(decl);
  StrCat(GetRecordSpelling(decl));
  return false;
}

bool Converter::VisitEnumType(clang::EnumType *type) {
  // The enums of C are integers.
  if (IsForeignEnum(type->getDecl())) {
    StrCat(GetUnboxedTypeAsString(type->getDecl()->getIntegerType()));
    return false;
  }
  WarnIfUnmapped(type->getDecl());
  StrCat(GetRecordSpelling(type->getDecl()));
  return false;
}

std::string
Converter::ConvertPointer(clang::Expr *expr,
                          std::optional<clang::QualType> implicit_convert_to,
                          int line) {
  log() << "ConvertPointer called from line " << line << '\n';
  PushExprKind push(*this, ExprKind::AddrOf);
  return ToString(expr, implicit_convert_to);
}

std::string Converter::ConvertFreshPointer(
    clang::Expr *expr, std::optional<clang::QualType> implicit_convert_to) {
  auto str = ConvertPointer(expr, implicit_convert_to);
  MarkFresh();
  return str;
}

std::string Converter::MakeFresh(std::string str) {
  if (isFresh()) {
    return str;
  }
  MarkFresh();
  return std::format("({}).clone()", std::move(str));
}

std::string Converter::ConvertFreshObject(clang::Expr *expr) {
  return ConvertFreshPointer(expr);
}

std::string Converter::ConvertPointerReceiver(
    clang::Expr *arg, std::string_view param_type,
    std::optional<clang::QualType> implicit_convert_to) {
  auto ptr = GetBoundTemporary(arg)
                 ? CreateTemporary(
                       arg, ctx_.getLValueReferenceType(
                                implicit_convert_to.value_or(arg->getType())))
                       .Expression()
                 : ConvertFreshObject(arg);
  if (param_type.empty()) {
    return ptr;
  }
  return std::format("({} as {})", ptr, param_type);
}

std::string Converter::ConvertElementPtr(clang::Expr *arg) {
  auto elem = ctx_.getAsArrayType(arg->getType())->getElementType();
  return std::format("({} as {})", ConvertFreshPointer(arg),
                     ToStringBase(ctx_.getPointerType(elem)));
}

Converter::Temporary Converter::CreateTemporary(clang::Expr *init,
                                                clang::QualType bound_type) {
  bool extended = IsExtendedTemporary(init->IgnoreImpCasts());
  auto *declarations = extended ? materialized_temp_bindings_
                       : full_expression_temporaries_
                           ? full_expression_temporaries_
                           : initializer_temporaries_;
  assert(declarations && "temporary outside the scope of its lifetime");
  // The bases of a library class are not objects of their own.
  if (auto *object = GetBoundTemporary(init)) {
    auto *base = bound_type.getNonReferenceType()->getAsCXXRecordDecl();
    auto *derived = object->getType()->getAsCXXRecordDecl();
    if (base && derived && base->hasDefinition() && derived->hasDefinition() &&
        derived->isDerivedFrom(base)) {
      bound_type = ctx_.getLValueReferenceType(object->getType());
    }
  }
  auto type = bound_type.getNonReferenceType();
  if (auto *object = GetBoundTemporary(init);
      object && type->isIncompleteArrayType() &&
      object->getType()->isConstantArrayType()) {
    auto temporary =
        CreateTemporary(object, ctx_.getLValueReferenceType(object->getType()));
    temporary.ref = ToUnboundedArray(std::move(temporary.ref), type);
    if (!temporary.expression.empty()) {
      temporary.expression =
          ToUnboundedArray(std::move(temporary.expression), type);
    }
    return temporary;
  }
  bool outer_borrows = std::exchange(borrows_, false);
  std::optional<std::string> inline_value;
  if (inline_temporaries_ && !temporaries_outlive_block_ && !extended &&
      !type.isDestructedType() &&
      !GetTemporaryPlacementInitializer(ctx_, init, type)) {
    inline_value = TemporaryValue(init, bound_type);
    if (!isRead()) {
      // The mutable borrows of the value end with it.
      if (borrows_ && init->HasSideEffects(ctx_)) {
        inline_value = std::format("{{ {} }}", *inline_value);
      }
      Temporary temporary;
      temporary.ref =
          TemporaryPointer(std::format("({})", *inline_value), type, false);
      temporary.expression = temporary.ref;
      borrows_ = outer_borrows;
      return temporary;
    }
  }
  bool is_static = extended && in_const_initializer_;
  Temporary temporary{.name = is_static ? NewStaticTempName() : NewTempName()};
  const auto &name = temporary.name;
  if (extended && !is_static && extending_decl_->isStaticLocal()) {
    CreateTemporaryOfGuardedStatic(temporary, init, bound_type);
    borrows_ = outer_borrows;
    return temporary;
  }
  if (auto *placement = GetTemporaryPlacementInitializer(ctx_, init, type);
      placement && !is_static) {
    Buffer buf(*this);
    ConvertIntoStorage(const_cast<clang::Expr *>(placement),
                       GetPlacementReceiver(name));
    *declarations +=
        std::format("temporary!({}: {} = {});", name,
                    llvm::StringRef(PlacementStorageType(type)).trim().str(),
                    PlacementStorageValue(type));
    temporary.binding =
        std::format("temporary!({}, {})", name, std::move(buf).str());
  } else {
    // One that may hold its own address doesn't move.
    bool in_place = placement && MayHoldOwnAddress(type);
    auto storage_type = in_place ? StaticPlaceType(type) : TemporaryType(type);
    std::string value;
    if (in_place) {
      Buffer buf(*this);
      ConstructStaticInPlace(type, placement);
      value = std::move(buf).str();
    } else if (inline_value) {
      value = std::move(*inline_value);
    } else if (is_static) {
      // The initializer of the static variable has temporaries of its own.
      Buffer buf(*this);
      ConvertFullExpression([&] { StrCat(TemporaryValue(init, bound_type)); });
      value = std::move(buf).str();
    } else {
      value = TemporaryValue(init, bound_type);
    }
    std::string static_mut = *keyword_mut_ ? "mut " : "";
    if (is_static && type.isDestructedType()) {
      value =
          std::format("{{ let __static: {} = {}; "
                      "libcc2rs::register_static_destructor(|| {}); "
                      "__static }}",
                      storage_type, value, StaticDestructorCall(name, nullptr));
    }
    if (is_static && LazyStaticInit()) {
      *declarations +=
          std::format("static mut {} : {}<{}> = {}::new(|| unsafe {{ {} }});",
                      name, GetLazyStaticType(nullptr), storage_type,
                      GetLazyStaticType(nullptr), value);
      temporary.ref =
          (in_place ? "&mut **" : "") + GetLazyStatic(name, nullptr);
      borrows_ = outer_borrows;
      return temporary;
    }
    if (is_static) {
      *declarations += std::format("static {}{} : {} = {};", static_mut, name,
                                   storage_type, value);
    } else {
      *declarations += std::format("temporary!({}: {} = {});", name,
                                   llvm::StringRef(storage_type).trim().str(),
                                   PlacementStorageValue(type));
      temporary.binding = std::format("temporary!({} = {})", name, value);
    }
  }
  temporary.ref = TemporaryPointer(name, type, is_static);
  if (!is_static) {
    temporary.expression = TemporaryReferencePointer(temporary.binding, type);
    temporary.binding += ';';
  }
  borrows_ = outer_borrows;
  return temporary;
}

// The initializer of the static variable runs in the function, but the
// temporary lives as long as the variable.
void Converter::CreateTemporaryOfGuardedStatic(Temporary &temporary,
                                               clang::Expr *init,
                                               clang::QualType bound_type) {
  auto type = bound_type.getNonReferenceType();
  auto *placement = GetTemporaryPlacementInitializer(ctx_, init, type);
  bool in_place = placement && MayHoldOwnAddress(type);
  auto storage_type = in_place ? StaticPlaceType(type) : TemporaryType(type);
  std::string value;
  {
    Buffer buf(*this);
    if (in_place) {
      ConstructStaticInPlace(type, placement);
    } else {
      ConvertFullExpression([&] { StrCat(TemporaryValue(init, bound_type)); });
    }
    value = std::move(buf).str();
  }
  const auto &name = temporary.name;
  *materialized_temp_bindings_ += std::format(
      "let {} = libcc2rs::StaticTemporary::<{}>::new();", name, storage_type);
  temporary.ref = GuardedStaticTemporaryPointer(name, type, in_place);
  temporary.binding = std::format("{}.init({});", name, value);
  if (type.isDestructedType()) {
    temporary.binding += std::format(
        "libcc2rs::register_{}_handler(Box::new(move || {} {{ "
        "Destructible::destroy(ReferenceBinding::bind_lvalue({})) }}));",
        IsThreadLocal(extending_decl_) ? "thread" : "exit", keyword_unsafe_,
        temporary.ref);
  }
  temporary.expression =
      std::format("{{ {} {} }}", temporary.binding, temporary.ref);
}

std::string Converter::GuardedStaticTemporaryPointer(std::string_view name,
                                                     clang::QualType,
                                                     bool in_place) {
  return std::format("&mut {}{}.get_mut()", in_place ? "**" : "*", name);
}

std::string Converter::TemporaryType(clang::QualType type) {
  return ToStringBase(type);
}

std::string Converter::TemporaryValue(clang::Expr *init,
                                      clang::QualType bound_type) {
  auto type = bound_type.getNonReferenceType();
  ScopedPush init_type(curr_init_type_, type);
  return ConvertFreshRValue(init, type);
}

std::string Converter::TemporaryPointer(std::string_view name, clang::QualType,
                                        bool is_static) {
  return is_static ? std::format("& mut *& raw mut {}", name)
                   : std::format("& mut {}", name);
}

std::string Converter::ToUnboundedArray(std::string pointer,
                                        clang::QualType array) {
  bool is_const = ctx_.getBaseElementType(array).isConstQualified();
  return std::format("(&raw {} *({}) as {})", is_const ? "const" : "mut",
                     pointer, ToString(ctx_.getPointerType(array)));
}

std::string Converter::TemporaryReferencePointer(std::string pointer,
                                                 clang::QualType) {
  return pointer;
}

std::string Converter::ConvertLValue(clang::Expr *expr) {
  PushExprKind push(*this, ExprKind::LValue);
  return ToString(expr);
}

std::string
Converter::ConvertRValue(clang::Expr *expr,
                         std::optional<clang::QualType> implicit_convert_to,
                         int line) {
  log() << "ConvertRValue called from line " << line << '\n';
  PushExprKind push(*this, ExprKind::RValue);
  return ToString(expr, implicit_convert_to);
}

std::string Converter::ConvertFreshRValue(
    clang::Expr *expr, std::optional<clang::QualType> implicit_convert_to) {
  std::string str;
  {
    PushExprKind push(*this, ExprKind::FreshRValue);
    str = ToString(expr, implicit_convert_to);
  }
  if (expr->getType()->isVoidType()) {
    MarkFresh();
    return str;
  }
  if (expr->getType()->isPointerType()) {
    if (!isFresh()) {
      MarkRead();
    }
    return str;
  }
  return MakeFresh(std::move(str));
}

// Whether the Rust type has more bits than the _BitInt.
static bool IsPaddedBitInt(const clang::ASTContext &ctx, clang::QualType type) {
  auto *bit_int = type->getAs<clang::BitIntType>();
  return bit_int && bit_int->getNumBits() != ctx.getTypeSize(type);
}

bool Converter::VisitBitIntType(clang::BitIntType *type) {
  auto size = ctx_.getTypeSize(clang::QualType(type, 0));
  if (size > 128) {
    ReportUnsupported("a _BitInt of more than 128 bits");
  }
  StrCat(std::format("{}{}", type->isUnsigned() ? 'u' : 'i', size));
  return false;
}

bool Converter::VisitComplexType(clang::ComplexType *type) {
  StrCat("::libcc2rs::Complex<");
  Convert(type->getElementType());
  StrCat('>');
  return false;
}

bool Converter::VisitVectorType(clang::VectorType *type) {
  if (type->getElementType()->isBooleanType()) {
    ReportUnsupported("a vector of booleans");
  }
  StrCat(std::format("::libcc2rs::Vector<[{}; {}], ::libcc2rs::Align{}>",
                     GetUnsafeTypeAsString(type->getElementType()),
                     type->getNumElements(),
                     ctx_.getTypeAlign(clang::QualType(type, 0)) / 8));
  return false;
}

bool Converter::VisitConstantArrayType(clang::ConstantArrayType *type) {
  StrCat('[');
  Convert(type->getElementType());
  auto size = GetNumAsString(type->getSize());
  StrCat(std::format("; {}]", size.c_str()));
  return false;
}

bool Converter::VisitVariableArrayType(clang::VariableArrayType *type) {
  StrCat(std::format("Box<[{}]>", ToString(type->getElementType())));
  return false;
}

bool Converter::VisitIncompleteArrayType(clang::IncompleteArrayType *type) {
  StrCat('[');
  Convert(type->getElementType());
  StrCat("; 0]");
  return false;
}

bool Converter::VisitReferenceType(clang::ReferenceType *type) {
  auto pointee_type = type->getPointeeType();
  if (pointee_type->isFunctionType()) {
    return Convert(ctx_.getPointerType(pointee_type));
  }
  StrCat(pointee_type.isConstQualified() ? "*const" : "*mut");
  return Convert(pointee_type);
}

std::vector<std::string>
Converter::GetFunctionPointerParamTypes(const clang::FunctionProtoType *proto) {
  bool is_member = std::exchange(is_member_function_type_, false);
  std::vector<std::string> types;
  for (auto p_ty : proto->param_types()) {
    if (UsesReturnSlot(p_ty)) {
      types.push_back(GetParameterObjectType(p_ty));
    } else if (IsReferenceToObject(p_ty)) {
      types.push_back(GetReferenceMarkerAsString(p_ty));
    } else {
      types.push_back(ToString(p_ty));
    }
  }
  if (proto->isVariadic()) {
    types.emplace_back("Box<[VaArg]>");
  }
  // A member function takes the object before the storage of its result.
  auto return_type = proto->getReturnType();
  if (UsesReturnSlot(return_type)) {
    types.insert(
        types.begin() + (is_member ? 1 : 0),
        ToString(ctx_.getPointerType(return_type.getUnqualifiedType())));
  }
  return types;
}

std::string
Converter::ConvertFunctionPointerType(const clang::FunctionProtoType *proto) {
  std::string result = "fn(";
  auto return_type = proto->getReturnType();
  bool return_slot = UsesReturnSlot(return_type);
  for (const auto &type : GetFunctionPointerParamTypes(proto)) {
    result += type + ',';
  }
  result += ')';
  if (!return_type->isVoidType() && !return_slot) {
    result +=
        std::format(" -> {}", IsReferenceToObject(return_type)
                                  ? GetReferenceMarkerAsString(return_type)
                                  : ToString(return_type));
  }
  return result;
}

bool Converter::VisitPointerType(clang::PointerType *type) {
  if (auto proto = GetPrototype(ctx_, type->getPointeeType())) {
    StrCat(std::format("Option<{} {}>", keyword_unsafe_,
                       ConvertFunctionPointerType(proto)));
    return false;
  }

  auto pointee_type = type->getPointeeType();
  StrCat(pointee_type.isConstQualified() ? "*const" : "*mut");
  if (pointee_type->isRecordType() &&
      IsAbstractUserClass(pointee_type->getAsRecordDecl())) {
    StrCat(keyword::kDyn);
  }
  return Convert(pointee_type);
}

bool Converter::VisitMemberPointerType(clang::MemberPointerType *type) {
  if (type->isMemberFunctionPointer()) {
    auto pointer = GetMemberFunctionAsPointer(ctx_, type);
    StrCat("MemberFunctionPointer<");
    ScopedValue member(is_member_function_type_, true);
    VisitPointerType(const_cast<clang::PointerType *>(
        pointer->castAs<clang::PointerType>()));
    StrCat('>');
    return false;
  }
  StrCat("DataMemberPointer");
  return false;
}

bool Converter::VisitDecayedType(clang::DecayedType *type) {
  return Convert(type->getDecayedType());
}

bool Converter::VisitTypedefType(clang::TypedefType *type) {
  return Convert(type->desugar());
}

bool Converter::VisitUsingType(clang::UsingType *type) {
  return Convert(type->desugar());
}

bool Converter::Convert(clang::Decl *decl) { return TraverseDecl(decl); }

void Converter::ConvertTopLevelDecls(clang::DeclContext *decls) {
  for (auto *child : decls->decls()) {
    if (IsUserDefinedDecl(child)) {
      if (!IsInMainFile(child) && decl_ids_.contains(GetID(child))) {
        continue;
      }
      ConvertNamespaceMember(child);
      if (!hoisted_records_.empty()) {
        StrCat(hoisted_records_);
        hoisted_records_.clear();
      }
    } else if (auto *linkage = clang::dyn_cast<clang::LinkageSpecDecl>(child)) {
      // A system header may include one that is translated in extern "C" {}.
      ConvertTopLevelDecls(linkage);
    }
  }
}

void Converter::ConvertForeignRecord(clang::RecordDecl *record) {
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(record)) {
    VisitCXXRecordDecl(cxx);
  } else {
    VisitRecordDecl(record);
  }
}

bool Converter::VisitTranslationUnitDecl(clang::TranslationUnitDecl *decl) {
  ConvertTopLevelDecls(decl);
  EmitRequirementImpls();
  for (size_t i = 0; i < aligned_storages_.size(); ++i) {
    VisitCXXRecordDecl(aligned_storages_[i]);
  }
  for (auto *record : GetForeignRecords()) {
    ConvertForeignRecord(record);
  }
  return false;
}

void Converter::SetRequirements(
    const std::vector<RuleRegistry::RequirementImpl> &requirements) {
  requirements_ = &requirements;
  boxed_vars_ = std::make_shared<BoxedVars>(ctx_, requirements);
}

void Converter::EmitRequirementImpls() {
  if (!requirements_) {
    return;
  }
  for (const auto &impl : *requirements_) {
    EmitRequirementImpl(impl);
  }
  ScopedValue without_const(requirement_without_const_, true);
  for (const auto &impl : *requirements_) {
    if (impl.from_iterator && impl.calls.empty()) {
      EmitRequirementImpl(impl);
    }
  }
}

void Converter::EmitRequirementImpl(const RuleRegistry::RequirementImpl &impl) {
  auto type = impl.types.front();
  auto *self = type->getAsRecordDecl();
  if (!impl.calls.empty()) {
    if (!forwarded_to_.contains(&impl)) {
      return;
    }
    if (decl_ids_.insert("OrphanRuleMarker").second) {
      StrCat("pub struct OrphanRuleMarker;");
    }
  } else if (!self || !IsUserDefinedDecl(self) || AsLambdaClass(type) ||
             IsUnusedLibraryDecl(self)) {
    return;
  }
  auto self_name = GetUnboxedTypeAsString(type);
  clang::FunctionDecl *first_method =
      impl.methods.empty()
          ? nullptr
          : const_cast<clang::FunctionDecl *>(impl.methods.front());
  ScopedValue push_fn(curr_function_, first_method);
  auto header =
      std::format("impl {} for {}", GetRequirementTraitPath(impl), self_name);
  if (!decl_ids_.insert(header).second) {
    return;
  }
  StrCat(header);
  PushBrace impl_brace(*this);
  EmitRequirementAliases(impl);
  for (const auto *method : impl.methods) {
    EmitRequirementMethod(method, GetOverloadTag(impl));
  }
}

clang::QualType Converter::GetRequirementParamType(clang::QualType type) {
  return requirement_without_const_ && type->isLValueReferenceType()
             ? ctx_.getLValueReferenceType(
                   type->getPointeeType().getUnqualifiedType())
             : type;
}

std::string Converter::GetStoragePointerAsString(std::string object) {
  return std::format("*mut {}", object);
}

std::string Converter::GetRequirementArgAsString(clang::QualType type) {
  return IsReferenceToObject(type) ? GetReferenceMarkerAsString(type)
                                   : GetUnboxedTypeAsString(type);
}

std::vector<std::string>
Converter::GetRequirementTraitArgs(const RuleRegistry::RequirementImpl &impl) {
  const auto &types = impl.types;
  auto *params = impl.params;
  size_t pack = types.size();
  for (unsigned i = 0; i < params->size(); ++i) {
    if (params->getParam(i)->isParameterPack()) {
      pack = i;
    }
  }
  std::vector<std::string> args;
  for (size_t i = 1; i < pack; ++i) {
    args.push_back(
        GetRequirementArgAsString(GetRequirementParamType(types[i])));
  }
  if (pack < types.size() || pack < params->size()) {
    std::string tuple = "(";
    for (size_t i = pack; i < types.size(); ++i) {
      tuple +=
          GetRequirementArgAsString(GetRequirementParamType(types[i])) + ',';
    }
    args.push_back(tuple + GetOverloadTag(impl) + ')');
  }
  if (!impl.calls.empty()) {
    args.push_back("OrphanRuleMarker");
  }
  return args;
}

std::string
Converter::GetRequirementTraitPath(const RuleRegistry::RequirementImpl &impl) {
  auto trait = impl.trait->getName().str();
  if (auto args = GetRequirementTraitArgs(impl); !args.empty()) {
    trait += '<' + llvm::join(args, ", ") + '>';
  }
  return trait;
}

void Converter::EmitRequirementAliases(
    const RuleRegistry::RequirementImpl &impl) {
  const auto &types = impl.types;
  for (auto *decl : impl.trait->decls()) {
    auto *alias = llvm::dyn_cast<clang::TypeAliasTemplateDecl>(decl);
    if (!alias) {
      continue;
    }
    auto loc = alias->getLocation();
    clang::TemplateArgumentListInfo args(loc, loc);
    auto *params = alias->getTemplateParameters();
    auto count = params->hasParameterPack()
                     ? types.size()
                     : std::min<size_t>(params->size(), types.size());
    for (auto type : llvm::ArrayRef(types).take_front(count)) {
      args.addArgument(
          clang::TemplateArgumentLoc(clang::TemplateArgument(type),
                                     ctx_.getTrivialTypeSourceInfo(type, loc)));
    }
    auto type = GetSema().CheckTemplateIdType(
        clang::ElaboratedTypeKeyword::None, clang::TemplateName(alias), loc,
        args, /*Scope=*/nullptr, /*ForNestedNameSpecifier=*/false);
    if (type.isNull()) {
      llvm::report_fatal_error(llvm::Twine("the requirement alias ") +
                               alias->getName() + " is not met");
    }
    StrCat(std::format("type {} = {};", alias->getName().str(),
                       GetRequirementArgAsString(type)));
  }
}

std::string
Converter::GetOverloadTag(const RuleRegistry::RequirementImpl &impl) {
  auto *create = RuleRegistry::GetInPlaceConstruction(impl);
  if (impl.calls.empty() || (create && !create->getConstructExpr())) {
    return "";
  }
  auto *method = const_cast<clang::FunctionDecl *>(impl.methods.front());
  ScopedValue push_fn(curr_function_, method);
  auto args = impl.trait->getName().str() + ',' +
              impl.types.front().getCanonicalType().getAsString();
  for (auto type : llvm::ArrayRef(impl.types).drop_front()) {
    args += ',' + GetRequirementArgAsString(type);
  }
  auto selected = create
                      ? create->getConstructExpr()->getConstructor()->getType()
                      : method->getType();
  auto &overloads = overloads_[args];
  auto [it, inserted] = overloads.try_emplace(
      selected.getCanonicalType().getAsString(), overloads.size());
  return it->second ? std::format("OverloadMarker::<{}>,", it->second) : "";
}

void Converter::EmitRequirementMethod(const clang::FunctionDecl *method,
                                      const std::string &overload_tag) {
  ScopedValue push_fn(curr_function_,
                      const_cast<clang::FunctionDecl *>(method));
  auto *body = clang::cast<clang::CompoundStmt>(method->getBody());
  assert(body->size() == 1 && "a requirement is one statement");
  auto *stmt = body->body_front();
  clang::VarDecl *object = nullptr;
  if (auto *decl = clang::dyn_cast<clang::DeclStmt>(stmt)) {
    assert(decl->isSingleDecl() && "a requirement declares one object");
    object = clang::cast<clang::VarDecl>(decl->getSingleDecl());
  }
  auto *expr = object ? object->getInit()
               : llvm::isa<clang::ReturnStmt>(stmt)
                   ? clang::cast<clang::ReturnStmt>(stmt)->getRetValue()
                   : clang::cast<clang::Expr>(stmt);
  auto *pattern = method->getTemplateInstantiationPattern();
  auto result = object ? object->getType() : method->getReturnType();
  bool storage = RequirementBuildsInStorage(method);
  bool has_pack =
      pattern->getNumParams() > 0 &&
      pattern->getParamDecl(pattern->getNumParams() - 1)->isParameterPack();
  unsigned fixed =
      has_pack ? pattern->getNumParams() - 1 : method->getNumParams();
  auto params = method->parameters();
  auto spell_param = [&](const clang::ParmVarDecl *param) {
    auto type = GetRequirementParamType(param->getType());
    return IsReferenceToObject(type) ? GetReferenceMarkerAsString(type)
                                     : ToString(type);
  };
  StrCat(keyword_unsafe_, keyword::kFn, method->getName().str());
  {
    PushParen paren(*this);
    if (storage && result->isReferenceType()) {
      StrCat(std::format(
          "__return: {},",
          GetStoragePointerAsString(GetRequirementArgAsString(result))));
    } else if (storage) {
      StrCat(GetReturnSlotParam(result));
    }
    for (auto *param : params.take_front(fixed)) {
      StrCat(std::format("{}: {},", GetNamedDeclAsString(param),
                         spell_param(param)));
    }
    if (has_pack) {
      std::string tuple = "__args: (";
      for (auto *param : params.drop_front(fixed)) {
        tuple += spell_param(param) + ',';
      }
      StrCat(tuple + overload_tag + ')');
    }
  }
  if (!storage && !result->isVoidType()) {
    StrCat(token::kArrow, GetRequirementArgAsString(result));
  }
  PushBrace brace(*this);
  if (has_pack) {
    std::string names;
    for (auto *param : params.drop_front(fixed)) {
      names += GetNamedDeclAsString(param) + ',';
    }
    if (!overload_tag.empty()) {
      names += "_,";
    }
    StrCat(std::format("let ({}) = __args;", names));
  }
  for (auto *param : params) {
    if (IsReferenceToObject(param->getType())) {
      auto name = GetNamedDeclAsString(param);
      StrCat(std::format("let {} = {};", name,
                         GetReferredObjectPointer(
                             name, GetRequirementParamType(param->getType()))));
    }
  }
  ScopedValue own_const(requirement_without_const_, false);
  PushExprKind push(*this, ExprKind::Void);
  ConvertFullExpression([&] {
    if (storage) {
      ScopedValue borrows(gives_back_borrows_, CopiesBorrowedObject(expr));
      InitializeReturnSlot(result, expr);
      return;
    }
    HoistMaterializedTempBindings hoist_temps(*this);
    if (result->isVoidType()) {
      Convert(expr);
      StrCat(token::kSemiColon);
      return;
    }
    if (result->isReferenceType()) {
      StrCat(GetReferenceMarker(result->isRValueReferenceType()), "::bind");
      PushParen bind(*this);
      ConvertVarInit(result, expr);
      return;
    }
    ConvertVarInit(result, expr);
  });
}

static void DumpVerbose(const clang::Decl *decl) {
  if (auto &out = log(); &out != &llvm::nulls()) {
    decl->dump(out);
  }
}

// The functions with the attributes constructor and destructor run before and
// after main.
void Converter::RegisterStartupFunction(const clang::FunctionDecl *decl) {
  auto *constructor = decl->getAttr<clang::ConstructorAttr>();
  auto *destructor = decl->getAttr<clang::DestructorAttr>();
  if (!constructor && !destructor) {
    return;
  }
  auto name = GetNamedDeclAsString(decl->getCanonicalDecl());
  if (decl->getNumParams() != 0) {
    ReportUnsupported("a constructor or destructor function with parameters");
    return;
  }
  auto call = std::format("{}();", name);
  auto get_priority = [&](auto *attr) {
    clang::Expr::EvalResult result;
    return attr->getPriority() &&
                   attr->getPriority()->EvaluateAsInt(result, ctx_)
               ? result.Val.getInt().getZExtValue()
               : kDefaultPriority;
  };
  if (constructor) {
    auto priority = get_priority(constructor);
    if (priority == kDefaultPriority) {
      // They run before the variables of the file are initialized.
      global_inits_.insert(global_inits_.begin() + startup_functions_++, call);
    } else {
      early_inits_.emplace(priority, call);
    }
  }
  if (destructor) {
    // The function that is registered first runs last.
    final_calls_.emplace(
        get_priority(destructor),
        std::format("::libcc2rs::register_exit_handler(Box::new(|| {} "
                    "{{ {} }}));",
                    keyword_unsafe_, call));
  }
}

bool Converter::VisitFunctionDecl(clang::FunctionDecl *decl) {
  if (auto method = clang::dyn_cast<clang::CXXMethodDecl>(decl)) {
    return VisitCXXMethodDecl(method);
  }
  if (!IsConvertibleFunctionDecl(decl) || IsReplacedDefinition(decl)) {
    return false;
  }
  // An instance of a template is also reached from its friend declarations.
  if (decl->isTemplateInstantiation() &&
      !converted_instances_.insert(decl).second) {
    return false;
  }
  if (IsInMainFile(decl)) {
    // The file may also be included by one that was converted.
    auto id = GetID(decl);
    if (decl_ids_.contains(id)) {
      return false;
    }
    main_file_ids_.push_back(std::move(id));
  } else if (!decl_ids_.insert(GetID(decl)).second) {
    return false;
  }
  DumpVerbose(decl);
  RegisterStartupFunction(decl);
  ScopedValue push_fn(curr_function_, decl);
  std::string function_name;
  if (decl->isMain()) {
    // main_0 is private.
    ConvertFunctionMain(decl);
    function_name = "main_0";
  } else {
    StrCat(AccessSpecifierAsString(decl->getAccess()));
    function_name = GetNamedDeclAsString(decl->getCanonicalDecl());
  }
  NoteDefinition(function_name);
  StrCat(keyword_unsafe_, keyword::kFn, std::move(function_name));
  {
    PushParen paren(*this);
    ConvertFunctionParameters(decl);
  }
  ConvertFunctionReturnType(decl);
  {
    PushBrace brace(*this);
    EmitFunctionPreamble(decl);
    ConvertFunctionBody(decl);
  }
  return false;
}

namespace {
// The names of the declarations that a statement refers to, except var.
class NameCollector : public clang::RecursiveASTVisitor<NameCollector> {
public:
  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    Add(expr->getDecl());
    return true;
  }
  bool VisitVarDecl(clang::VarDecl *var) {
    Add(var);
    return true;
  }

  // Whether the name is that of another declaration.
  bool IsAmbiguous(const clang::VarDecl *var) const {
    auto it = names_.find(var->getName());
    return it != names_.end() && it->second.size() > 1;
  }

private:
  void Add(const clang::ValueDecl *decl) {
    if (decl->getDeclName().isIdentifier()) {
      names_[decl->getName()].insert(decl->getCanonicalDecl());
    }
  }

  llvm::StringMap<llvm::SmallPtrSet<const clang::Decl *, 2>> names_;
};
} // namespace

void Converter::EmitHoistedDecls(clang::Stmt *body) {
  auto vars = GetHoistedVars(body);
  // The variables have the same scope, which is larger than in C++.
  NameCollector names;
  names.TraverseStmt(body);
  for (auto *var : vars) {
    if (var->getDeclName().isIdentifier() && names.IsAmbiguous(var)) {
      var->setDeclName(&ctx_.Idents.get(
          std::format("{}_{}", var->getName().str(), num_labels_++)));
    }
    EmitHoistedDecl(var);
    if (NeedsScopedDestructor(var)) {
      StrCat(
          std::format("let mut _dtor_{} = None;", GetNamedDeclAsString(var)));
      hoisted_guards_.insert(var);
    }
  }
}

void Converter::EmitHoistedDecl(clang::VarDecl *decl) {
  hoisted_decls_.insert(decl);
  ScopedValue hoisting(hoisting_, true);
  if (ConvertVarDeclSkipInit(decl)) {
    auto *record = decl->getType()->getAsRecordDecl();
    bool aligned = GetStorageAlignment(decl).has_value();
    StrCat(token::kAssign, aligned ? "libcc2rs::Aligned::new(" : "",
           record && IsUserDefinedDecl(record) &&
                   !HasValueDefaultConstructor(record)
               ? ConvertVarZeroInit(decl)
               : ConvertVarDefaultInit(decl),
           aligned ? ")" : "", token::kSemiColon);
  }
}

void Converter::ConvertGotoBlock(clang::Stmt *body) {
  HoistMaterializedTempBindings hoist_temps(*this);
  ScopedValue push(hoisted_decls_, {});
  auto outer_objects = scoped_objects_.size();
  EmitHoistedDecls(body);

  auto convert_blocks = [&](llvm::function_ref<void()> entry) {
    StrCat("goto_block!");
    {
      PushParen paren(*this);
      PushBrace outer(*this);
      StrCat("'__entry: {");
      entry();
      if (auto *compound = clang::dyn_cast<clang::CompoundStmt>(body)) {
        for (auto *child : compound->body()) {
          ConvertFlat(child);
        }
      } else {
        ConvertFlat(body);
      }
      StrCat('}');
    }
    StrCat(token::kSemiColon);
  };
  if (auto labels = GetSetjmpLabels(body); !labels.empty()) {
    ConvertJumpFrame(body, labels, convert_blocks);
  } else {
    convert_blocks([] {});
  }
  scoped_objects_.resize(outer_objects);
}

void Converter::ConvertJumpFrame(
    clang::Stmt *block, llvm::ArrayRef<const clang::LabelDecl *> labels,
    llvm::function_ref<void(llvm::function_ref<void()>)> convert_blocks) {
  // The gotos to labels out of it are those out of the try block that it is.
  bool is_try =
      try_body_ && try_body_->stmt && try_body_->stmt->getTryBlock() == block;
  TryBody body{.function = curr_function_,
               .stmt = is_try ? try_body_->stmt : nullptr};
  std::string body_as_string;
  {
    ScopedValue in_try(try_body_, &body);
    ScopedValue break_try(break_try_, &body);
    ScopedValue continue_try(continue_try_, &body);
    Buffer buf(*this);
    convert_blocks([&] {
      for (size_t i = 0; i < labels.size(); ++i) {
        StrCat(std::format("if __jumps.enters({}) {{", i));
        for (auto *var : llvm::reverse(GetHoistedVars(block))) {
          if (hoisted_guards_.contains(var) && !IsInScope(var, labels[i])) {
            EmitDestroyHoisted(var);
          }
        }
        StrCat(std::format("goto!('{}); }}", GetLabelName(labels[i])));
      }
    });
    body_as_string = std::move(buf).str();
  }
  StrCat(std::format(
      "let __jumps = ::libcc2rs::JumpFrame::new();"
      "loop {{ match __jumps.run::<{}>(|| {} {{ {} ::libcc2rs::Flow::Next }}) "
      "{{ None => {{}} Some(::libcc2rs::Flow::Next) => break,",
      body.returns ? GetFunctionResultAsString(curr_function_->getReturnType())
                   : "()",
      keyword_unsafe_, body_as_string));
  EmitFlowArms(body, "Some");
  StrCat("_ => unreachable!(), } }");
}

void Converter::StartBlock(std::string_view label) {
  StrCat(std::format("}} '{}: {{", label));
}

void Converter::ConvertFlat(clang::Stmt *stmt) {
  if (auto *label = clang::dyn_cast<clang::LabelStmt>(stmt)) {
    if (IsJumpTarget(label->getDecl())) {
      StartBlock(GetLabelName(label->getDecl()));
    }
    ConvertFlat(label->getSubStmt());
  } else if (auto *sc = clang::dyn_cast<clang::SwitchCase>(stmt)) {
    StartBlock(case_labels_.at(sc));
    ConvertFlat(sc->getSubStmt());
  } else if (stmt == block_value_) {
    StrCat("__value", token::kAssign);
    Convert(clang::cast<clang::Expr>(stmt));
    StrCat(token::kSemiColon);
  } else if (!IsFlattened(stmt)) {
    Convert(stmt);
  } else if (auto *attributed = clang::dyn_cast<clang::AttributedStmt>(stmt)) {
    ConvertFlat(attributed->getSubStmt());
  } else if (auto *compound = clang::dyn_cast<clang::CompoundStmt>(stmt)) {
    auto scope = scoped_objects_.size();
    for (auto *child : compound->body()) {
      ConvertFlat(child);
    }
    EndScope(scope);
  } else if (auto *branch = clang::dyn_cast<clang::IfStmt>(stmt)) {
    ConvertFlatIf(branch);
  } else if (auto *loop = clang::dyn_cast<clang::WhileStmt>(stmt)) {
    ConvertFlatLoop(nullptr, loop->getConditionVariableDeclStmt(),
                    loop->getCond(), nullptr, loop->getBody(),
                    /*tests_first=*/true);
  } else if (auto *loop = clang::dyn_cast<clang::DoStmt>(stmt)) {
    ConvertFlatLoop(nullptr, nullptr, loop->getCond(), nullptr, loop->getBody(),
                    /*tests_first=*/false);
  } else if (auto *loop = clang::dyn_cast<clang::ForStmt>(stmt)) {
    ConvertFlatLoop(loop->getInit(), loop->getConditionVariableDeclStmt(),
                    loop->getCond(), loop->getInc(), loop->getBody(),
                    /*tests_first=*/true);
  } else if (auto *sw = clang::dyn_cast<clang::SwitchStmt>(stmt)) {
    ConvertFlatSwitch(sw);
  } else {
    curr_loc_ = stmt->getBeginLoc();
    ReportUnsupported("a jump into this statement");
  }
}

void Converter::ConvertFlatScope(clang::Stmt *stmt) {
  auto scope = scoped_objects_.size();
  ConvertFlat(stmt);
  EndScope(scope);
}

void Converter::EmitDestroyHoisted(const clang::VarDecl *var) {
  StrCat(std::format("_dtor_{} = None;", GetNamedDeclAsString(var)));
}

void Converter::DestroyHoisted(size_t count) {
  for (size_t i = scoped_objects_.size(); i-- > count;) {
    EmitDestroyHoisted(scoped_objects_[i]);
  }
}

void Converter::EndScope(size_t count) {
  if (scoped_objects_.size() > count) {
    StrCat(token::kSemiColon);
    DestroyHoisted(count);
    scoped_objects_.resize(count);
  }
}

void Converter::EmitJumpUnless(clang::Expr *cond, std::string_view label) {
  StrCat(keyword::kIf, token::kNot);
  {
    PushParen paren(*this);
    ConvertCondition(cond);
  }
  StrCat(std::format("{{ goto!('{}); }}", label));
}

void Converter::ConvertFlatIf(clang::IfStmt *stmt) {
  auto scope = scoped_objects_.size();
  Convert(stmt->getInit());
  Convert(stmt->getConditionVariableDeclStmt());
  auto else_label = NewLabel();
  EmitJumpUnless(stmt->getCond(), else_label);
  ConvertFlatScope(stmt->getThen());
  if (auto *branch = stmt->getElse()) {
    auto end = NewLabel();
    StrCat(std::format("goto!('{});", end));
    StartBlock(else_label);
    ConvertFlatScope(branch);
    StartBlock(end);
  } else {
    StartBlock(else_label);
  }
  EndScope(scope);
}

void Converter::ConvertFlatLoop(clang::Stmt *init, clang::DeclStmt *cond_var,
                                clang::Expr *cond, clang::Expr *inc,
                                clang::Stmt *body, bool tests_first) {
  ScopedValue break_try(break_try_, nullptr);
  ScopedValue continue_try(continue_try_, nullptr);
  auto begin = NewLabel();
  auto next = inc || !tests_first ? NewLabel() : begin;
  auto end = NewLabel();
  auto scope = scoped_objects_.size();
  Convert(init);
  auto loop_scope = scoped_objects_.size();
  StartBlock(begin);
  if (tests_first) {
    Convert(cond_var);
    if (cond) {
      EmitJumpUnless(cond, end);
    }
  }
  {
    ScopedValue break_goto(break_goto_, end);
    ScopedValue break_scope(break_scope_, loop_scope);
    ScopedValue continue_goto(continue_goto_, next);
    // It destroys the variable of the condition if there is no increment.
    ScopedValue continue_scope(
        continue_scope_, next == begin ? loop_scope : scoped_objects_.size());
    ConvertFlatScope(body);
  }
  if (next != begin) {
    StartBlock(next);
    Convert(inc);
    StrCat(token::kSemiColon);
  }
  if (!tests_first) {
    EmitJumpUnless(cond, end);
  }
  StrCat(token::kSemiColon);
  DestroyHoisted(loop_scope);
  StrCat(std::format("goto!('{});", begin));
  StartBlock(end);
  EndScope(scope);
}

void Converter::ConvertFlatSwitch(clang::SwitchStmt *stmt) {
  auto scope = scoped_objects_.size();
  Convert(stmt->getInit());
  Convert(stmt->getConditionVariableDeclStmt());
  auto end = NewLabel();
  auto otherwise = end;
  // The cases are listed from the last to the first.
  std::vector<clang::SwitchCase *> cases;
  for (auto *sc = stmt->getSwitchCaseList(); sc; sc = sc->getNextSwitchCase()) {
    cases.push_back(sc);
  }
  StrCat(std::format("match {{ {} }}", ConvertRValue(stmt->getCond())));
  {
    PushBrace arms(*this);
    for (auto *sc : llvm::reverse(cases)) {
      auto label = case_labels_[sc] = NewLabel();
      if (auto *case_stmt = clang::dyn_cast<clang::CaseStmt>(sc)) {
        StrCat("__v if ");
        ConvertCaseTest(case_stmt);
        StrCat(std::format("=> {{ goto!('{}); }}", label));
      } else {
        otherwise = label;
      }
    }
    StrCat(std::format("_ => {{ goto!('{}); }}", otherwise));
  }
  ScopedValue break_try(break_try_, nullptr);
  ScopedValue break_goto(break_goto_, end);
  ScopedValue break_scope(break_scope_, scoped_objects_.size());
  ConvertFlatScope(stmt->getBody());
  StartBlock(end);
  EndScope(scope);
}

bool Converter::LeavesDestructorBody(const clang::Stmt *stmt) const {
  if (!stmt || clang::isa<clang::Expr>(stmt)) {
    return false;
  }
  if (auto *decls = clang::dyn_cast<clang::DeclStmt>(stmt)) {
    return llvm::any_of(decls->decls(), [this](const clang::Decl *decl) {
      auto *var = clang::dyn_cast<clang::VarDecl>(decl);
      return var && NeedsScopedDestructor(var);
    });
  }
  return clang::isa<clang::ReturnStmt>(stmt) ||
         llvm::any_of(stmt->children(), [this](const clang::Stmt *child) {
           return LeavesDestructorBody(child);
         });
}

void Converter::ConvertSizeEffects(clang::QualType type) {
  while (type->isArrayType() || type->isPointerType()) {
    if (auto *array = ctx_.getAsVariableArrayType(type);
        array && array->getSizeExpr() &&
        array->getSizeExpr()->HasSideEffects(ctx_)) {
      StrCat("let _ =", ConvertFreshRValue(array->getSizeExpr()),
             token::kSemiColon);
    }
    type = type->isArrayType() ? ctx_.getAsArrayType(type)->getElementType()
                               : type->getPointeeType();
  }
}

void Converter::ConvertFunctionBody(clang::FunctionDecl *decl) {
  ScopedValue constant(constant_evaluated_, decl->isConsteval());
  NoteReferences(decl->getBody());
  if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(decl)) {
    // The derived classes are destroyed already.
    EmitVPtrWrites(dtor->getParent());
  }
  if (CallsAlloca(decl->getBody())) {
    StrCat("let __frame = ::libcc2rs::Frame::default();");
  }
  if (auto *coroutine = GetCoroutineBody(decl)) {
    ConvertCoroutine(decl, coroutine);
    return;
  }
  if (auto *dtor = clang::dyn_cast<clang::CXXDestructorDecl>(decl)) {
    if (auto *body = clang::dyn_cast<clang::CXXTryStmt>(decl->getBody())) {
      ConvertBodyStmts(body);
      return;
    }
    if (MayThrow(dtor)) {
      // The members are destroyed even if the destructor of the class, or of
      // another member, throws.
      EmitMemberGuards(dtor->getParent());
      ConvertBodyStmts(decl->getBody());
      return;
    }
    if (auto members = DestroyMembers(dtor->getParent()); !members.empty()) {
      // A return and the end of the local objects come before the members.
      bool is_block = LeavesDestructorBody(decl->getBody());
      ScopedValue block(destructor_block_, is_block ? decl : nullptr);
      if (is_block) {
        StrCat("'__body:");
      }
      PushBrace brace(*this, is_block);
      ConvertBodyStmts(decl->getBody());
    } else {
      ConvertBodyStmts(decl->getBody());
    }
    StrCat(DestroyMembers(dtor->getParent()));
    return;
  }
  for (auto *param : decl->parameters()) {
    ConvertSizeEffects(param->getOriginalType());
  }
  ConvertBodyStmts(decl->getBody());
  if (decl->getReturnType()->isVoidType()) {
    return;
  }
  if (clang::isa<clang::CXXTryStmt>(decl->getBody())) {
    StrCat(decl->isMain()
               ? "0"
               : R"(panic!("ub: non-void function does not return a value"))");
    return;
  }
  auto compound = clang::dyn_cast<clang::CompoundStmt>(decl->getBody());
  if (decl->isMain() && compound &&
      (compound->body_empty() ||
       !clang::isa<clang::ReturnStmt>(compound->body_back()))) {
    StrCat('0');
    return;
  }
  if (!compound) {
    return;
  }
  if (compound->body_empty() || IsGotoBlock(compound) ||
      !clang::isa<clang::ReturnStmt>(compound->body_back())) {
    // In C the caller only must not use the value.
    StrCat(ctx_.getLangOpts().CPlusPlus
               ? R"(panic!("ub: non-void function does not return a value"))"
               : GetUnboxedDefaultAsString(decl->getReturnType()));
  }
}

bool Converter::VisitFunctionTemplateDecl(clang::FunctionTemplateDecl *decl) {
  // A template that the library declares first is translated where the program
  // or a header of ours defines it.
  auto *canonical = decl->getCanonicalDecl();
  bool hidden =
      decl->isThisDeclarationADefinition() &&
      ctx_.getSourceManager().isInSystemHeader(canonical->getLocation());
  if (!clang::isa<clang::CXXMethodDecl>(decl->getTemplatedDecl()) &&
      decl != canonical && !hidden) {
    return false;
  }
  llvm::SmallVector<clang::FunctionDecl *> specs(decl->specializations());
  for (auto *function_decl : specs) {
    if (function_decl->getTemplateSpecializationKind() ==
            clang::TSK_ExplicitSpecialization ||
        IsLibraryOnlySpecialization(function_decl) ||
        IsUnusedLibraryDecl(function_decl)) {
      continue;
    }
    // A friend declaration may follow the definition.
    auto *definition = function_decl->getDefinition();
    VisitFunctionDecl(definition ? definition : function_decl);
  }
  return false;
}

bool Converter::VisitVarTemplateDecl(clang::VarTemplateDecl *decl) {
  llvm::SmallVector<clang::VarTemplateSpecializationDecl *> specs(
      decl->specializations());
  for (auto *var_decl : specs) {
    if (!IsUnusedLibraryDecl(var_decl)) {
      VisitVarDecl(var_decl);
    }
  }
  return false;
}

bool Converter::NeedsMut(const clang::VarDecl *decl, clang::QualType type,
                         llvm::StringRef name) const {
  auto *method_or_null =
      curr_function_ ? clang::dyn_cast<clang::CXXMethodDecl>(curr_function_)
                     : nullptr;
  return ((hoisted_decls_.contains(decl) || NeedsScopedDestructor(decl) ||
           (!type.isConstQualified() && !type->isReferenceType())) &&
          ((method_or_null == nullptr) || !IsTraitMethod(method_or_null)) &&
          !IsGlobalVar(decl));
}

bool Converter::ConvertVarDeclSkipInit(clang::VarDecl *decl) {
  auto qual_type = GetConvertedVarType(decl);
  if (IsVaListType(qual_type) && decl->isLocalVarDecl()) {
    StrCat(keyword::kLet, keyword_mut_, GetNamedDeclAsString(decl),
           token::kColon);
    Convert(qual_type);
    return true;
  }

  auto name = GetNamedDeclAsString(decl);
  if (decl->isFileVarDecl()) {
    if ((decl->isThisDeclarationADefinition() ==
             clang::VarDecl::DeclarationOnly &&
         !decl->hasInit()) ||
        decl->hasAttr<clang::AliasAttr>() || IsReplacedDefinition(decl) ||
        globals_.contains(name)) {
      return false;
    }
    StrCat(AccessSpecifierAsString(decl->getAccess()), keyword::kStatic,
           keyword_mut_);
    // Another file may still define one without a definition.
    if (!is_undefined_) {
      globals_.insert(name);
      ENSURE(decl_ids_.insert(GetID(decl)).second);
      // A variable of a thread is initialized when it is first used.
      if (decl->getTLSKind() == clang::VarDecl::TLS_None &&
          !IsConstantTable(decl)) {
        global_inits_.push_back(ForceGlobalInit(decl));
      }
    }
  } else if (decl->isStaticLocal()) {
    if (!globals_.insert(name).second) {
      return false;
    }
    StrCat(keyword::kStatic, keyword_mut_);
  } else if (decl->isLocalVarDecl()) {
    StrCat(keyword::kLet);
  }

  if (NeedsMut(decl, qual_type, name)) {
    // If this decl requires 'mut', print it irregardless of the model
    StrCat(keyword::kMut);
  }
  StrCat(name, token::kColon);
  if (clang::isa<clang::ParmVarDecl>(decl) && UsesReturnSlot(decl->getType())) {
    StrCat(GetParameterObjectType(decl->getType()));
    return true;
  }
  bool is_lazy = IsGlobalVar(decl) && LazyStaticInit();
  if (is_lazy) {
    StrCat(GetLazyStaticType(decl), token::kLt);
  }
  auto alignment = GetStorageAlignment(decl);
  if (alignment) {
    StrCat("libcc2rs::Aligned<");
  }
  if (HasFlexibleInit(decl)) {
    StrCat(GetFlexibleStorage(ToString(qual_type), decl));
  } else if (is_lazy && ConstructsStaticInPlace(decl)) {
    StrCat(StaticPlaceType(qual_type));
  } else {
    Convert(qual_type);
  }
  if (alignment) {
    StrCat(std::format(", libcc2rs::Align{}>", *alignment));
  }
  if (is_lazy) {
    StrCat(token::kGt);
  }
  return true;
}

void Converter::ConvertVarDeclInitializer(clang::VarDecl *decl) {
  if (IsLibraryConstant(decl)) {
    const auto &value = *GetLibraryConstantValue(decl);
    auto type = decl->getType().getUnqualifiedType();
    clang::Expr *literal;
    if (type->isBooleanType()) {
      literal = new (ctx_) clang::CXXBoolLiteralExpr(!value.getInt().isZero(),
                                                     type, decl->getLocation());
    } else if (value.isInt()) {
      literal = clang::IntegerLiteral::Create(ctx_, value.getInt(), type,
                                              decl->getLocation());
    } else {
      literal = clang::FloatingLiteral::Create(
          ctx_, value.getFloat(), /*isexact=*/true, type, decl->getLocation());
    }
    ConvertVarInit(type, literal);
    return;
  }
  if (is_undefined_) {
    auto value = ConvertVarZeroInit(decl);
    StrCat(EmitsReprCForRecords() && ConstructsStaticInPlace(decl)
               ? std::format("Box::new({})", value)
               : value);
    return;
  }
  // Rust-only argument conversions can need temporaries even when Clang
  // supplies no ExprWithCleanups for the initializer.
  std::string declarations;
  ScopedValue scope(full_expression_temporaries_, &declarations);
  auto start = rs_code_->size();
  // The one of a static local variable is registered when it is initialized.
  bool registers_destructor =
      NeedsStaticDestructor(decl) &&
      !(stores_global_later_ && self_referential_statics_.contains(decl));
  bool in_place = ConstructsStaticInPlace(decl);
  if (registers_destructor) {
    StrCat(std::format("{{ let __static: {} = ", GetStaticType(decl)));
  }
  if (takes_static_value_) {
    StrCat("libcc2rs::take_static_value()");
  } else if (stores_global_later_) {
    StrCat(ConvertStaticStorage(decl));
  } else if (in_place) {
    ScopedValue constant(constant_evaluated_,
                         decl->hasInit() &&
                             HasConstantEvaluatedInit(ctx_, decl));
    ConvertStaticInPlace(decl);
  } else if (IsGlobalVar(decl) && IsConstantTable(decl)) {
    ConvertConstantTable(decl);
  } else if (decl->hasInit()) {
    ScopedValue constant(constant_evaluated_,
                         HasConstantEvaluatedInit(ctx_, decl));
    ConvertVarInit(decl->getType(), decl->getInit());
  } else if (!clang::isa<clang::ParmVarDecl>(decl)) {
    StrCat(ConvertVarDefaultInit(decl));
  }
  if (registers_destructor) {
    StrCat(std::format("; libcc2rs::register_{}_destructor(|| {}); __static }}",
                       IsThreadLocal(decl) ? "thread" : "static",
                       StaticDestructorCall(GetNamedDeclAsString(decl), decl)));
  }
  if (!declarations.empty()) {
    rs_code_->insert(start, "{ " + declarations);
    StrCat('}');
  }
}

void Converter::EmitHoistedInArmAssignment(clang::VarDecl *decl) {
  if (decl->hasInit() || decl->getType()->isVariableArrayType()) {
    EmitVarAssignment(decl, decl->getInit());
  }
}

void Converter::EmitVarAssignment(clang::VarDecl *decl, clang::Expr *init) {
  StrCat(GetVarPlace(decl), token::kAssign);
  if (!init) {
    StrCat(ConvertVarDefaultInit(decl), token::kSemiColon);
    return;
  }
  ScopedValue extending(extending_decl_, decl);
  ScopedValue constant(constant_evaluated_,
                       decl->hasInit() && HasConstantEvaluatedInit(ctx_, decl));
  ConvertFullExpression([&] { ConvertVarInit(decl->getType(), init); });
  StrCat(token::kSemiColon);
}

bool Converter::ConvertVarDecl(clang::VarDecl *decl) {
  if (hoisted_decls_.contains(decl)) {
    EmitHoistedInArmAssignment(decl);
    return false;
  }

  HoistMaterializedTempBindings hoist_temps(*this);
  ScopedValue extending(extending_decl_, decl);
  if (decl->isLocalVarDecl() && !IsGlobalVar(decl) && decl->hasInit() &&
      ReferencesVar(decl->getInit(), decl)) {
    if (decl->getType()->isReferenceType()) {
      llvm::report_fatal_error(
          "self-referential initializer of a reference is not supported");
    }
    if (auto *list = GetSelfReadingList(decl->getInit(), decl)) {
      ScopedValue variable(self_reading_var_, decl);
      hoisted_decls_.insert(decl);
      ConvertVarDeclSkipInit(decl);
      bool aligned = GetStorageAlignment(decl).has_value();
      StrCat(token::kAssign, aligned ? "libcc2rs::Aligned::new(" : "",
             decl->getType()->isArrayType() ? ConvertVarDefaultInit(decl)
                                            : ConvertVarZeroInit(decl),
             aligned ? ")" : "", token::kSemiColon);
      ConvertInitListIntoStorage(list, GetPlacementReceiver(GetVarPlace(decl)));
      return false;
    }
    if (DefaultInitHasSideEffects(ctx_, decl->getType())) {
      // The constructor runs on storage that the initializer can refer to.
      if (ConstructsVarInPlace(decl)) {
        EmitLocalObject(decl);
        return true;
      }
      llvm::report_fatal_error("self-referential initializer of a variable "
                               "whose default initialization has side effects "
                               "is not supported");
    }
    EmitHoistedDecl(decl);
    EmitHoistedInArmAssignment(decl);
    return false;
  }

  if (ConstructsVarInPlace(decl)) {
    EmitLocalObject(decl);
    return true;
  }

  if (!ConvertVarDeclSkipInit(decl)) {
    // Skip global variables declared extern
    return false;
  }
  ScopedValue static_init(in_const_initializer_,
                          decl->isFileVarDecl() || decl->isStaticLocal());
  StrCat(token::kAssign);
  bool aligned = GetStorageAlignment(decl).has_value();
  StrCat(aligned ? "libcc2rs::Aligned::new(" : "");
  ConvertVarDeclInitializer(decl);
  StrCat(aligned ? ")" : "");
  StrCat(token::kSemiColon);
  return false;
}

void Converter::ConvertConstantTable(const clang::VarDecl *decl) {
  StrCat(GetConstantTable(decl, [&](const auto *named) {
    auto *record = clang::dyn_cast<clang::RecordDecl>(named);
    return record ? GetRecordName(record) : GetNamedDeclAsString(named);
  }));
}

void Converter::ConvertGlobalVarDecl(clang::VarDecl *decl) {
  HoistMaterializedTempBindings hoist_temps(*this);
  ScopedValue extending(extending_decl_, decl);
  if (!ConvertVarDeclSkipInit(decl)) {
    // Skip global variables declared extern
    return;
  }
  NoteDefinition(GetNamedDeclAsString(decl));
  NoteReferences(decl->getInit());
  ScopedValue static_init(in_const_initializer_,
                          decl->isFileVarDecl() || decl->isStaticLocal());
  StrCat(token::kAssign);
  bool aligned = GetStorageAlignment(decl).has_value();
  if (LazyStaticInit() && IsConstantTable(decl)) {
    StrCat(GetLazyStaticType(decl), "::constant(");
    StrCat(aligned ? "libcc2rs::Aligned::new(" : "");
    ConvertConstantTable(decl);
    StrCat(aligned ? ")" : "");
    StrCat(token::kCloseParen, token::kSemiColon);
    return;
  }
  if (LazyStaticInit() && IsLargeStatic(decl)) {
    StrCat(GetLazyStaticType(decl), "::new(|__p|", keyword_unsafe_);
    {
      PushBrace push(*this);
      StrCat(aligned ? "let __p = &raw mut (*__p).value;" : "");
      InitializeLargeStatic(decl);
      if (NeedsStaticDestructor(decl)) {
        StrCat(std::format(
            "libcc2rs::register_static_destructor(|| {});",
            StaticDestructorCall(GetNamedDeclAsString(decl), decl)));
      }
    }
    StrCat(token::kCloseParen, token::kSemiColon);
    return;
  }
  {
    if (LazyStaticInit()) {
      StrCat(GetLazyStaticType(decl), "::new(||");
    }
    StrCat(keyword_unsafe_);
    {
      PushBrace push(*this);
      if (HasFlexibleInit(decl)) {
        StrCat("let mut __storage = libcc2rs::WithFlexibleArray::new(");
        ConvertVarDeclInitializer(decl);
        StrCat(");");
        if (auto init = std::exchange(flexible_init_, std::nullopt)) {
          auto type = init->elements->getType();
          StrCat(std::format("__storage.write::<{}>({}, ",
                             GetUnsafeTypeAsString(type), init->offset));
          ConvertVarInit(type, init->elements);
          StrCat(");");
        }
        StrCat("__storage");
      } else {
        StrCat(aligned ? "libcc2rs::Aligned::new(" : "");
        ConvertVarDeclInitializer(decl);
        StrCat(aligned ? ")" : "");
      }
    }
    if (LazyStaticInit()) {
      StrCat(token::kCloseParen);
    }
  }
  StrCat(token::kSemiColon);
}

bool Converter::VisitVarDecl(clang::VarDecl *decl) {
  if (clang::isa<clang::VarTemplatePartialSpecializationDecl>(decl) ||
      decl->getDeclContext()->isDependentContext()) {
    return false;
  }

  if (IsReturnedVariable(decl)) {
    ConvertReturnedVariable(decl);
    return false;
  }

  if (IsGlobalVar(decl)) {
    if (InitRefersToItself(decl)) {
      if (decl->isStaticLocal() && !HasConstantEvaluatedInit(ctx_, decl)) {
        self_referential_statics_.insert(decl);
      }
      ConvertSelfReferentialGlobal(decl);
    } else {
      ScopedValue takes_value(takes_static_value_,
                              decl->isStaticLocal() && HasStaticGuard(decl));
      ConvertGlobalVarDecl(decl);
    }
    EmitScopedDestructor(decl);
  } else if (!ConvertVarDecl(decl)) {
    EmitScopedDestructor(decl);
  }

  if (auto *decomp = clang::dyn_cast<clang::DecompositionDecl>(decl)) {
    for (auto *binding : decomp->bindings()) {
      if (auto *holding = binding->getHoldingVar()) {
        StrCat(token::kSemiColon);
        VisitVarDecl(holding);
      }
    }
  }

  return false;
}

// The variable is the storage of the result, and is destroyed unless a return
// statement ends its scope.
void Converter::ConvertReturnedVariable(clang::VarDecl *decl) {
  auto name = GetNamedDeclAsString(decl);
  auto type = decl->getType()->getPointeeType();
  auto pointer = ToString(decl->getType());
  auto slot = GetReturnSlotReceiver("__return");
  StrCat(std::format("let {}: {} = {}{};", name, pointer, slot,
                     *keyword_unsafe_ ? " as " + pointer : ""));
  if (auto *init = decl->getInit()) {
    InitializeReturnSlot(type.getUnqualifiedType(), init);
  }
  if (TypeNeedsDestruction(type)) {
    StrCat(std::format(
        "; let _returned_{0} = ::libcc2rs::ReturnGuard::new({{ let __object = "
        "{1}; move || {{ {2} }} }})",
        name, slot, DestroyElement("__object", "0")));
  }
}

bool Converter::NeedsScopedDestructor(const clang::VarDecl *decl) const {
  if (!decl->isLocalVarDecl() || IsGlobalVar(decl)) {
    return false;
  }
  return VarTypeNeedsDestructor(decl->getType()) ||
         decl->hasAttr<clang::CleanupAttr>() || GetArrayDeletion(decl);
}

bool Converter::NeedsStaticDestructor(const clang::VarDecl *decl) const {
  return IsGlobalVar(decl) && !decl->getType()->isReferenceType() &&
         decl->getType().isDestructedType();
}

bool Converter::VarTypeNeedsDestructor(clang::QualType type) const {
  return !type->isReferenceType() && TemporaryNeedsDestructor(type);
}

bool Converter::TemporaryNeedsDestructor(clang::QualType type) const {
  if (auto lambda = AsLambdaClass(type);
      lambda && LambdaNeedsDestruction(lambda)) {
    return true;
  }
  return TypeNeedsDestruction(type);
}

std::string Converter::StaticDestructorCall(std::string_view name,
                                            const clang::VarDecl *decl) {
  return std::format("Destructible::destroy(ReferenceBinding::bind_lvalue({}))",
                     GetLazyStatic(name, decl));
}

void Converter::EmitScopedDestructor(const clang::VarDecl *decl) {
  if (!NeedsScopedDestructor(decl)) {
    return;
  }
  auto name = GetNamedDeclAsString(decl);
  auto guard = GetScopeGuard(decl);
  StrCat(token::kSemiColon);
  if (hoisted_guards_.contains(decl)) {
    StrCat(std::format("_dtor_{} = Some({})", name, guard));
    scoped_objects_.push_back(decl);
    return;
  }
  StrCat(std::format("let _dtor_{} = {}", name, guard));
}

std::string Converter::GetScopeGuard(const clang::VarDecl *decl) {
  auto name = GetNamedDeclAsString(decl);
  auto *cleanup = decl->getAttr<clang::CleanupAttr>();
  if (auto *deletion = GetArrayDeletion(decl)) {
    PushExprKind push(*this, ExprKind::Void);
    return std::format("{{ let {0} = {0}.clone(); ScopeGuard::new(move || {1} "
                       "{{ {2}; }}) }}",
                       name, keyword_unsafe_, ToString(deletion));
  }
  if (!cleanup) {
    return DestructorGuard(GetVarPlace(decl));
  }
  // The function is called with the address of the variable, before the
  // destructor.
  auto *function = cleanup->getFunctionDecl();
  auto type = decl->getType();
  auto *var = const_cast<clang::VarDecl *>(decl);
  auto loc = decl->getLocation();
  auto *ref = clang::DeclRefExpr::Create(ctx_, {}, {}, var, false, loc, type,
                                         clang::VK_LValue);
  clang::Expr *address = clang::UnaryOperator::Create(
      ctx_, ref, clang::UO_AddrOf, ctx_.getPointerType(type), clang::VK_PRValue,
      clang::OK_Ordinary, loc, false, {});
  auto param = function->getParamDecl(0)->getType();
  if (!ctx_.hasSameUnqualifiedType(param, address->getType())) {
    address =
        clang::ImplicitCastExpr::Create(ctx_, param, clang::CK_BitCast, address,
                                        nullptr, clang::VK_PRValue, {});
  }
  bool destroys = VarTypeNeedsDestructor(type);
  auto guard = std::format(
      "{{ let __address = {}; ScopeGuard::new(move || {} {{ {}({}); }}) }}",
      ConvertFreshRValue(address), keyword_unsafe_,
      GetNamedDeclAsString(function->getCanonicalDecl()),
      *keyword_unsafe_ ? "__address" : "__address.clone()");
  return destroys ? std::format("({}, {})", guard,
                                DestructorGuard(GetVarPlace(decl)))
                  : guard;
}

std::string Converter::DestructorGuard(std::string_view name) {
  return std::format("DestroyGuard::new(&raw mut {})", name);
}

bool Converter::IsPassThroughRule(clang::Expr *expr) {
  const auto *rule = RuleRegistry::GetExprRule(ctx_, expr);
  if (!rule || rule->body.size() != 1) {
    return false;
  }
  // The rule returns its argument, or a reference to it.
  auto *operand = rule->refExprOperand();
  auto &body = operand ? *operand : rule->body;
  if (body.size() != 1) {
    return false;
  }
  auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(&body[0]);
  if (!ph) {
    return false;
  }
  // A pointer to the elements of a container argument is a new pointer.
  auto *call = clang::dyn_cast<clang::CallExpr>(expr);
  return !call || !ParamIsElementPtr(
                      expr,
                      RuleRegistry::GetRuleArgs(ctx_, call, call->getArgs(),
                                                call->getNumArgs())[ph->n],
                      ph->n);
}

bool Converter::IsObjectInUnion(const clang::FieldDecl *field) const {
  if (!field->getParent()->isUnion() || GetBaseOfField(field) ||
      field->getType()->isReferenceType()) {
    return false;
  }
  if (!field->getType().isTriviallyCopyableType(ctx_)) {
    return true;
  }
  // The Rust types of some that are trivially copyable in C++, such as the
  // iterators of containers, aren't Copy.
  auto type = ctx_.getBaseElementType(field->getType());
  while (auto array = GetStdArray(type)) {
    type = ctx_.getBaseElementType(array->first);
  }
  auto *record = type->getAsCXXRecordDecl();
  return record && !record->isLambda() && !RecordDerivesCopy(type);
}

bool Converter::HasObjectInUnion(const clang::RecordDecl *decl) const {
  return decl->isUnion() &&
         llvm::any_of(decl->fields(), [&](const clang::FieldDecl *field) {
           return IsObjectInUnion(field);
         });
}

bool Converter::RecordDerivesCopy(clang::QualType type) const {
  auto decl = type->getAsRecordDecl();
  if (auto cxx = llvm::dyn_cast<clang::CXXRecordDecl>(decl);
      cxx && cxx->isLambda()) {
    return false;
  }
  if (auto rule = RuleRegistry::Search(ctx_, type).first) {
    auto &derives = rule->type_info.derives;
    return std::find(derives.begin(), derives.end(), "Copy") != derives.end();
  }
  decl = decl->getDefinition();
  return decl && RecordDerivesCopyTrait(decl);
}

bool Converter::RecordDerivesCopyTrait(const clang::RecordDecl *decl) const {
  if (decl->isUnion()) {
    return !HasObjectInUnion(decl);
  }
  // A union has the bytes of its members copied, even if the copies of them are
  // deleted.
  return (HasDefaultedCopyConstructor(decl) ||
          IsTriviallyCopyableButDeleted(decl)) &&
         !HasUserCopyConstructor(decl) && RecordHasCopyableFields(decl);
}

bool Converter::RecordHasCopyableFields(const clang::RecordDecl *decl) const {
  if (TypeNeedsDestruction(ctx_.getCanonicalTagType(decl))) {
    return false;
  }
  for (auto *f : GetAllFields(decl)) {
    if (IsFunctionPointer(f->getType()) && !TypeIsCopyable(f->getType())) {
      return false;
    }

    // Look recursively into fields that are RecordDecl, or arrays of them
    if (auto field_type = ctx_.getBaseElementType(f->getType());
        field_type->getAsRecordDecl()) {
      if (!RecordDerivesCopy(field_type)) {
        return false;
      }
    }
  }

  return true;
}

bool Converter::VisitRecordDecl(clang::RecordDecl *decl) {
  DumpVerbose(decl);

  // VisitCXXRecordDecl already visited the record
  if (clang::isa<clang::CXXRecordDecl>(decl)) {
    return true;
  }

  if (!decl->isCompleteDefinition()) {
    return false;
  }

  if (!record_decls_.MarkDefined(GetRecordName(decl))) {
    return false;
  }

  EmitRustStructOrUnion(decl);

  return false;
}

void Converter::ConvertInnerRecords(clang::RecordDecl *decl) {
  for (auto *d : decl->decls()) {
    if (auto *nested = clang::dyn_cast<clang::RecordDecl>(d)) {
      if (!nested->isImplicit()) {
        inner_structs_[GetID(nested)] = GetRecordName(nested);
        if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(nested)) {
          VisitCXXRecordDecl(cxx);
        } else {
          VisitRecordDecl(nested);
        }
      }
    }
    if (auto *nested_tmpl = clang::dyn_cast<clang::ClassTemplateDecl>(d)) {
      llvm::SmallVector<clang::ClassTemplateSpecializationDecl *> specs(
          nested_tmpl->specializations());
      for (auto *spec : specs) {
        if (IsLibraryOnlySpecialization(spec)) {
          continue;
        }
        inner_structs_[GetID(spec)] = GetRecordName(spec);
        VisitCXXRecordDecl(spec);
      }
    }
  }
}

void Converter::EmitRustStructOrUnion(clang::RecordDecl *decl) {
  max_record_depth_ = std::max(max_record_depth_, GetRecordDepth(decl));
  // Enums and static variables. In rust they live outside the record
  for (auto *d : decl->decls()) {
    if (auto *enum_decl = llvm::dyn_cast<clang::EnumDecl>(d)) {
      VisitEnumDecl(enum_decl);
    }
    if (auto *var_decl = clang::dyn_cast<clang::VarDecl>(d)) {
      if (auto *def = var_decl->getDefinition();
          def && var_decl->getInstantiatedFromStaticDataMember() &&
          !var_decl->hasInit()) {
        var_decl = def;
      }
      VisitVarDecl(var_decl);
    }
    if (auto *friend_decl = clang::dyn_cast<clang::FriendDecl>(d)) {
      if (auto *fn = clang::dyn_cast_or_null<clang::FunctionDecl>(
              friend_decl->getFriendDecl());
          fn && fn->isThisDeclarationADefinition()) {
        VisitFunctionDecl(fn);
      }
      if (auto *tmpl = clang::dyn_cast_or_null<clang::FunctionTemplateDecl>(
              friend_decl->getFriendDecl())) {
        llvm::SmallVector<clang::FunctionDecl *> specs(tmpl->specializations());
        for (auto *spec : specs) {
          // Those of other classes are converted with them.
          if (spec->isThisDeclarationADefinition() &&
              !clang::isa<clang::CXXMethodDecl>(spec)) {
            VisitFunctionDecl(spec);
          }
        }
      }
    }
  }

  ConvertInnerRecords(decl);

  if (decl->isUnion()) {
    EmitRustUnion(decl);
    return;
  }

  // Derived traits
  if (EmitsReprCForRecords()) {
    EmitReprC(decl);
  }
  EmitDerives(decl);
  EmitByteSizeAttr(decl);

  // Fields
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  // A type is public even if it is a private member, as public types may have
  // it in their traits, like the iterators of a container of it.
  StrCat(keyword::kPub, keyword::kStruct, GetRecordName(decl));
  {
    PushBrace brace(*this);
    // Those at the address of the object. The others are copied and destroyed
    // in the order of the members.
    auto is_first = [&](const clang::FieldDecl *field) {
      auto *base = field->getType()->getAsCXXRecordDecl();
      return IsEmptyBase(field) && !base->hasNonTrivialCopyConstructor() &&
             !base->hasNonTrivialMoveConstructor() &&
             !base->hasNonTrivialCopyAssignment() &&
             !base->hasNonTrivialMoveAssignment() &&
             base->hasTrivialDestructor();
    };
    for (auto *field : GetAllFields(decl)) {
      if (is_first(field)) {
        VisitFieldDecl(field);
      }
    }
    bool vptr = cxx && HasVPtr(cxx);
    auto storages = GetPackedBitStorages(decl);
    auto emit_storage = [&](const clang::FieldDecl *before) {
      for (const auto &storage : storages) {
        if (storage.before == before) {
          StrCat(std::format("{}: [u8; {}],", storage.name, storage.size));
        }
      }
    };
    for (auto *field : GetAllFields(decl)) {
      if (vptr && !GetBaseOfField(field)) {
        EmitVPtrField(cxx);
        vptr = false;
      }
      emit_storage(field);
      if (!IsPackedBitField(field) && !is_first(field)) {
        VisitFieldDecl(field);
      }
    }
    if (vptr) {
      EmitVPtrField(cxx);
    }
    emit_storage(nullptr);
    if (HasEmptyField(decl)) {
      StrCat("__empty: EmptyObject,");
    }
  }

  // C++ method decls and traits
  if (cxx) {
    EmitVTables(cxx);
    EmitVirtualDestructors(cxx);
    ConvertCXXRecordMethods(cxx);
    ConvertVirtualMethods(cxx);
    DeclareRecordTraits(cxx);
    AddAssignmentTraits(cxx);
    EmitIteratorTraits(cxx);
  }
  AddDefaultTrait(decl);
}

void Converter::EmitIteratorTraits(const clang::CXXRecordDecl *decl) {
  auto *traits = RuleDecls::IteratorTraits(
      *sema_, ctx_.getCanonicalTagType(decl), decl->getLocation());
  if (!traits) {
    return;
  }
  static constexpr const char *kAssociatedTypes[] = {
      "DifferenceType", "ValueType", "Pointer", "Reference",
      "IteratorCategory"};
  StrCat(keyword::kImpl, "IteratorTraits for", GetRecordName(decl));
  PushBrace impl_brace(*this);
  for (auto [name, member] :
       llvm::zip_equal(kAssociatedTypes, RuleDecls::kIteratorTraitsMembers)) {
    StrCat(
        std::format("type {} = {};", name,
                    GetRequirementArgAsString(RuleDecls::IteratorTraitsMember(
                        *sema_, traits, member))));
  }
}

void Converter::AddAssignmentTraits(const clang::CXXRecordDecl *decl) {
  auto *method = GetWrappedCopyAssignment(decl);
  if (!method) {
    return;
  }
  auto record_name = GetRecordName(decl);
  auto param_type = method->getParamDecl(0)->getType();
  for (const auto *trait : {&kCopyAssignable, &kMoveAssignable}) {
    if (trait == &kMoveAssignable ? !WrapsMoveAssignment(decl)
                                  : !WrapsCopyAssignment(decl)) {
      continue;
    }
    converted_record_traits_.emplace(record_name, trait->name);
    const auto &spelling = GetRecordTraitSpelling(*trait);
    StrCat(keyword::kImpl, trait->name, "for", record_name);
    PushBrace impl_brace(*this);
    StrCat(GetAssignmentTraitSignature(*trait));
    PushBrace fn_brace(*this);
    // An argument by value is constructed from the source.
    clang::QualType source_type = ctx_.getCanonicalTagType(decl);
    if (trait == &kCopyAssignable) {
      source_type.addConst();
    }
    auto arg = GetReferredObjectPointer(
        "src", ctx_.getLValueReferenceType(source_type));
    if (!param_type->isReferenceType() && !UsesReturnSlot(param_type)) {
      if (auto *ctor = GetConvertedCopyOrMoveConstructor(
              decl, trait == &kMoveAssignable)) {
        arg = std::format("{{ {} {}::{}({}, {}::bind({})); {} }}",
                          CreatePlacementStorage(param_type), record_name,
                          GetCtorName(ctor), GetPlacementReceiver(),
                          GetReferenceMarker(ctor->isMoveConstructor()), arg,
                          TakePlacementValue(param_type));
      } else {
        arg = ConvertCloneThroughPointer(arg);
      }
    } else if (!param_type->isReferenceType()) {
      if (auto *ctor = GetConvertedCopyOrMoveConstructor(
              decl, trait == &kMoveAssignable)) {
        StrCat(std::format("object!(__o, {}::{}({}::bind({})));", record_name,
                           GetCtorName(ctor),
                           GetReferenceMarker(ctor->isMoveConstructor()), arg));
      } else {
        StrCat(std::format("object!(__o, {}, |__o| ({}).write({}));",
                           record_name, GetStorageReceiver("__o"),
                           ConvertCloneThroughPointer(arg)));
      }
      arg = std::format("{}::bind({})", GetParameterObjectMarker(),
                        GetReturnSlotArg(GetPlacementReceiver("__o")));
    } else {
      arg = std::format("{}::bind({})",
                        GetReferenceMarker(param_type->isRValueReferenceType()),
                        arg);
    }
    std::string receiver = spelling.receiver;
    if (method->getRefQualifier() == clang::RQ_RValue) {
      receiver = std::format("{}::bind({})", GetReferenceMarker(true),
                             GetReferredObjectPointer(
                                 "this", ctx_.getLValueReferenceType(
                                             ctx_.getCanonicalTagType(decl))));
    } else if (method->isConst()) {
      receiver = std::format(
          "{}::bind({})", GetReferenceMarker(false),
          GetReferredObjectPointer(
              "this", ctx_.getLValueReferenceType(
                          clang::QualType(ctx_.getCanonicalTagType(decl))
                              .withConst())));
    }
    StrCat(std::format("{}::{}({}, {});", GetUFCSName(method),
                       GetMethodName(method), receiver, arg),
           "this");
  }
}

std::string
Converter::GetAssignmentTraitSignature(const RecordTrait &trait) const {
  return std::format(
      "unsafe fn {}(this: LvalueRef<Self>, src: {}) -> LvalueRef<Self>",
      trait.method, GetCopyOrMoveSourceType(trait));
}

std::string Converter::GetCopyOrMoveSourceType(const RecordTrait &trait,
                                               std::string_view self) const {
  if (&trait == &kMoveAssignable) {
    return std::format("{}<{}>", GetReferenceMarker(true), self);
  }
  return std::format("{}<Const<{}>>", GetReferenceMarker(false), self);
}

void Converter::ConvertTemplateInstantiatedCtors(clang::CXXRecordDecl *decl) {
  for (auto c : GetTemplateInstantiatedCtors(decl)) {
    if (decl_ids_.contains(GetID(c))) {
      continue;
    }
    StrCat(keyword::kImpl, GetRecordName(decl));
    PushBrace brace(*this);
    VisitCXXMethodDecl(c);
  }
}

void Converter::ConvertLateInstantiatedMethods(clang::CXXRecordDecl *decl) {
  // Members that are defined outside of the class are visited there, among them
  // the explicit specializations of a member template.
  auto predicate = [](clang::CXXMethodDecl *method) {
    return IsEmittableMethod(method) && method->hasBody() &&
           !(method->isOutOfLine() && !method->isTemplateInstantiation()) &&
           !decl_ids_.contains(GetMethodID(method));
  };
  // The default constructor of a template may not have been instantiated yet.
  if (!decl->isUnion()) {
    AddDefaultTrait(decl);
  }
  ConvertCXXMethodDecls(
      decl, std::format("{} {}", keyword::kImpl, GetRecordName(decl)),
      predicate);
  ConvertCopyOrMoveTraitImpls(decl, predicate);
}

void Converter::ConvertCopyOrMoveTraitImpls(
    const clang::CXXRecordDecl *decl,
    bool (*predicate)(clang::CXXMethodDecl *)) {
  ForEachMethod(decl, [&](clang::CXXMethodDecl *method) {
    if (predicate(method) && GetMethodTrait(method) &&
        !IsDerivedCopyOrMove(method)) {
      VisitCXXMethodDecl(method);
    }
  });
}

void Converter::ConvertCopyOrMoveTraitImpl(clang::CXXMethodDecl *method,
                                           const RecordTrait &trait) {
  std::string body;
  {
    Buffer buf(*this);
    ConvertCXXMethodDecl(method);
    body = std::move(buf).str();
  }
  if (body.empty()) {
    return;
  }
  converted_record_traits_.emplace(GetRecordName(method->getParent()),
                                   trait.name);
  StrCat(keyword::kImpl, trait.name, "for", GetRecordName(method->getParent()));
  PushBrace brace(*this);
  StrCat(body);
  if (&trait == &kDestructible && HasVirtualDelete(method->getParent())) {
    StrCat(std::format("{} fn delete_object(this: {}) {{ "
                       "Self::delete_virtual(this) }}",
                       keyword_unsafe_, GetGenericPointer("Self")));
  }
}

void Converter::ConvertCXXRecordMethods(clang::CXXRecordDecl *decl) {
  ConvertCXXMethodDecls(
      decl, std::format("{} {}", keyword::kImpl, GetRecordName(decl)),
      IsEmittableMethod);
  ConvertCopyOrMoveTraitImpls(decl, IsEmittableMethod);
}

std::string Converter::DestroyMembers(const clang::CXXRecordDecl *decl) {
  std::string out;
  for (auto *field : FieldsToDestroy(decl)) {
    out += DestroyMember(field);
  }
  return out;
}

std::string Converter::DestroyMember(const clang::FieldDecl *field) {
  return std::format("Destructible::destroy(ReferenceBinding::bind_lvalue(&"
                     "raw mut (*this).{}));\n",
                     GetNamedDeclAsString(field));
}

std::string Converter::DestroyObject() {
  return "Destructible::destroy(ReferenceBinding::bind_lvalue(this));";
}

void Converter::EmitDerives(const clang::RecordDecl *decl) {
  if (clang::isa<clang::CXXRecordDecl>(decl)) {
    StrCat("#[derive(TypeTraits)]");
    for (auto *attribute : GetTrueTypeTraits(decl)) {
      StrCat(std::format("#[{}]", attribute));
    }
  }
  StrCat("#[derive(");
  for (auto *attr : GetStructAttributes(decl)) {
    StrCat(attr, ',');
  }
  StrCat(")]");
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
      cxx && HasVirtualDelete(cxx) &&
      !ImplementsRecordTrait(decl, kDestructible)) {
    StrCat("#[virtual_delete]");
  }
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
      cxx && !ImplementsRecordTrait(decl, kDestructible) &&
      !cxx->hasTrivialDestructor() && cxx->getDestructor() &&
      MayThrow(cxx->getDestructor())) {
    StrCat("#[throwing_destructor]");
  }
  if (auto methods = GetMemberwiseMethods(decl); !methods.empty()) {
    StrCat("#[memberwise(");
    for (auto *method : methods) {
      StrCat(method, ',');
    }
    StrCat(")]");
  }
}

// Whether an object of the class has no state, so that nothing writes it.
bool Converter::IsEmptyClass(const clang::CXXRecordDecl *decl) const {
  return EmitsReprCForRecords() && decl && decl->hasDefinition() &&
         !decl->isUnion() && !decl->isLambda() && decl->isEmpty() &&
         IsUserDefinedDecl(decl) &&
         llvm::all_of(GetAllFields(decl), [&](const clang::FieldDecl *field) {
           return IsEmptyBase(field);
         });
}

// Whether the field is a base that has no storage of its own.
bool Converter::IsEmptyBase(const clang::FieldDecl *field) const {
  if (!EmitsReprCForRecords() || !GetBaseOfField(field) ||
      GetVirtualBasePointer(field)) {
    return false;
  }
  auto *base = field->getType()->getAsCXXRecordDecl();
  if (!IsEmptyClass(base)) {
    return false;
  }
  auto *record = GetRecordOfField(field);
  const auto &layout = ctx_.getASTRecordLayout(record);
  if (!layout.getBaseClassOffset(base->getDefinition()).isZero()) {
    return false;
  }
  // Two objects of one class have different addresses, so the first member is
  // after a base of its class.
  return record->field_empty() || layout.getFieldOffset(0) == 0 ||
         record->isPolymorphic() ||
         llvm::any_of(record->bases(), [](const auto &other) {
           return !other.getType()->getAsCXXRecordDecl()->isEmpty();
         });
}

bool Converter::HasEmptyField(const clang::RecordDecl *decl) const {
  return EmitsReprCForRecords() &&
         llvm::all_of(GetAllFields(decl),
                      [&](const clang::FieldDecl *field) {
                        return IsEmptyBase(field);
                      }) &&
         !(clang::isa<clang::CXXRecordDecl>(decl) &&
           HasVPtr(clang::cast<clang::CXXRecordDecl>(decl))) &&
         !ctx_.getTypeSizeInChars(ctx_.getCanonicalTagType(decl)).isZero();
}

void Converter::EmitReprC(clang::RecordDecl *decl) {
  if (auto alignment = GetPackedAlignment(decl)) {
    StrCat(std::format("#[repr(C, packed({}))]", *alignment));
    return;
  }
  auto alignment = ctx_.getTypeAlign(ctx_.getCanonicalTagType(decl)) / 8;
  if (decl->hasAttr<clang::AlignedAttr>() ||
      (alignment > GetFieldAlignment(decl) && !OmitsVPtr(decl))) {
    StrCat(std::format("#[repr(C, align({}))]", alignment));
    return;
  }
  StrCat("#[repr(C)]");
}

void Converter::EmitRustUnion(clang::RecordDecl *decl) {
  EmitReprC(decl);
  EmitDerives(decl);

  StrCat(keyword::kPub, keyword::kUnion, GetRecordName(decl));
  {
    PushBrace brace(*this);
    if (llvm::all_of(decl->fields(), [](const clang::FieldDecl *field) {
          return field->isUnnamedBitField();
        })) {
      StrCat("__empty: u8,");
    }
    for (auto *field : decl->fields()) {
      if (field->isUnnamedBitField()) {
        continue;
      }
      if (IsPackedBitField(field)) {
        auto storage = GetBitStorage(field);
        StrCat(std::format("{} {}: [u8; {}],", keyword::kPub, storage.name,
                           storage.size));
        continue;
      }
      VisitFieldDecl(field);
    }
  }

  // Its copy constructor is trivial if it has one.
  if (HasObjectInUnion(decl) && HasDefaultedCopyConstructor(decl)) {
    StrCat(std::format("impl Clone for {} {{ fn clone(&self) -> Self {{ "
                       "unsafe {{ std::ptr::read(self) }} }} }}",
                       GetRecordName(decl)));
  }
  AddDefaultTrait(decl);
  ConvertUnionMethods(decl);
}

void Converter::ConvertUnionMethods(clang::RecordDecl *decl) {
  if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl)) {
    ConvertCXXRecordMethods(cxx);
    DeclareRecordTraits(cxx);
    AddAssignmentTraits(cxx);
  }
}

bool Converter::VisitCXXRecordDecl(clang::CXXRecordDecl *decl) {
  DumpVerbose(decl);

  if (!IsConvertibleCXXRecordDecl(decl)) {
    return false;
  }

  if (!decl->isStruct() && !decl->isClass() && !decl->isUnion()) {
    // FIXME: improve error handling
    assert(0 && "unsupported record kind");
    return false;
  }

  ConvertTemplateInstantiatedCtors(decl);

  if (!record_decls_.MarkDefined(GetRecordName(decl))) {
    // Other translation units may instantiate members this one did not, and
    // define those that are only declared in the class.
    ConvertInnerRecords(decl);
    if (!IsAbstractUserClass(decl)) {
      ConvertLateInstantiatedMethods(decl);
    }
    return false;
  }

  if (IsAbstractUserClass(decl)) {
    ConvertAbstractClass(decl);
    return false;
  }

  DefineImplicitMembers(*sema_, decl);
  EmitRustStructOrUnion(decl);
  return false;
}

bool Converter::VisitCXXMethodDecl(clang::CXXMethodDecl *decl) {
  DumpVerbose(decl);
  if (!ShouldConvertMethod(decl)) {
    return false;
  }
  if (decl->getDescribedFunctionTemplate() || decl->isDependentContext() ||
      ((!decl->isPureVirtual() || !IsTraitMethod(decl)) && !decl->hasBody())) {
    return false;
  }
  if (!decl_ids_.insert(GetMethodID(decl)).second) {
    return false;
  }
  ScopedValue push_fn(curr_function_, decl);

  if (auto *trait = GetMethodTrait(decl)) {
    ConvertCopyOrMoveTraitImpl(decl, *trait);
    return false;
  }
  if (decl->isOutOfLine() && !decl->overridden_methods().empty() &&
      !UsesVTable(decl->getParent())) {
    return ConvertOutOfLineVirtualMethod(decl);
  }
  if (decl->isOutOfLine() && !decl->isTemplateInstantiation()) {
    return ConvertOutOfLineMethod(decl);
  }
  return ConvertCXXMethodDecl(decl);
}

bool Converter::ShouldConvertMethod(const clang::CXXMethodDecl *decl) {
  // What the headers of the system define outside a class, like the hash of a
  // std::vector<bool>, accesses the classes of others.
  if (auto *pattern = decl->getTemplateInstantiationPattern();
      pattern && decl->isOutOfLine() &&
      ctx_.getSourceManager().isInSystemHeader(pattern->getLocation())) {
    return false;
  }
  return IsConvertibleCXXMethodDecl(decl);
}

bool Converter::ConvertOutOfLineMethod(clang::CXXMethodDecl *decl) {
  StrCat(keyword::kImpl, GetRecordName(decl->getParent()));
  PushBrace impl_brace(*this);
  return ConvertCXXMethodDecl(decl);
}

std::string Converter::GetMethodName(const clang::CXXMethodDecl *decl) {
  NoteReference(decl);
  if (auto *trait = GetMethodTrait(decl)) {
    return trait->method;
  }
  if (auto method = GetInitMethod(decl)) {
    return *method;
  }
  if (clang::isa<clang::CXXDestructorDecl>(decl)) {
    return kDestructorName;
  }
  if (const char *name = GetCopyOrMoveName(decl);
      name && CanUseCopyOrMoveName(decl, name)) {
    return name;
  }
  if (IsOverloadedMethod(decl)) {
    return GetOverloadedFunctionName(decl);
  }
  if (auto *conversion = clang::dyn_cast<clang::CXXConversionDecl>(decl)) {
    auto name = GetConversionName(conversion);
    bool shared = llvm::any_of(
        conversion->getParent()->methods(),
        [&](const clang::CXXMethodDecl *method) {
          auto *other = clang::dyn_cast<clang::CXXConversionDecl>(method);
          return other &&
                 other->getCanonicalDecl() != conversion->getCanonicalDecl() &&
                 GetConversionName(other) == name;
        });
    return shared ? name + std::format("_{}", GetMethodIndex(conversion))
                  : name;
  }
  return GetNamedDeclAsString(decl);
}

std::string
Converter::GetConversionName(const clang::CXXConversionDecl *decl) const {
  auto name = "to_" + GetUnsafeTypeAsString(decl->getConversionType());
  ToIdentifier(name);
  return HasMethodNamed(decl->getParent(), name) ? GetFunctionBaseName(decl)
                                                 : name;
}

bool Converter::ConvertCXXMethodDecl(clang::CXXMethodDecl *decl) {
  if (auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(decl)) {
    return VisitCXXConstructorDecl(ctor);
  }

  bool is_trait = GetMethodTrait(decl);
  if (!is_trait &&
      (decl->isStatic() ||
       (!IsTraitMethod(decl) && !IsAbstractUserClass(decl->getParent())))) {
    StrCat(AccessSpecifierAsString(decl->getAccess()));
  }
  auto name = GetMethodName(decl);
  NoteDefinition(std::format("{}::{}", GetRecordName(decl->getParent()), name));
  StrCat(keyword_unsafe_, keyword::kFn, std::move(name));

  {
    PushParen paren(*this);
    if (decl->isImplicitObjectMemberFunction()) {
      StrCat(GetSelfMaybeWithMut(decl), token::kComma);
    }
    ConvertFunctionParameters(decl);
  }
  ConvertFunctionReturnType(decl);
  if (decl->isPureVirtual() && IsTraitMethod(decl)) {
    StrCat(token::kSemiColon);
  } else {
    PushBrace body(*this);
    EmitFunctionPreamble(decl);
    ConvertFunctionBody(decl);
  }
  return false;
}

std::string Converter::GetSelfMaybeWithMut(const clang::CXXMethodDecl *decl) {
  if (TakesReferenceReceiver(decl)) {
    auto type = decl->getFunctionObjectParameterReferenceType();
    return std::format(
        "this: {}<{}>", GetReferenceMarker(type->isRValueReferenceType()),
        type.getNonReferenceType().isConstQualified() ? "Const<Self>" : "Self");
  }
  bool is_mut = MethodNeedsMutableReceiver(decl);
  if (GetRecordTrait(decl) || IsMethodOnPtr(decl)) {
    return is_mut ? "this: *mut Self" : "this: *const Self";
  }
  return is_mut ? "&mut self" : "&self";
}

std::string Converter::GetCtorName(clang::CXXConstructorDecl *decl) {
  NoteReference(decl);
  if (auto method = GetInitMethod(decl)) {
    return *method;
  }
  if (decl->isCopyOrMoveConstructor()) {
    if (const char *name = GetCopyOrMoveName(decl);
        CanUseCopyOrMoveName(decl, name)) {
      return name;
    }
    return std::format("construct_{}", GetCtorIndex(decl));
  }
  return GetNumberOfConvertingCtors(decl->getParent()) != 1
             ? std::format("construct_{}", GetCtorIndex(decl))
             : kConstructName;
}

// The names in a list of Rust parameters.
static std::string GetParameterNames(std::string_view params) {
  std::string names;
  int depth = 0;
  size_t start = 0;
  for (size_t i = 0; i < params.size(); ++i) {
    char c = params[i];
    if (c == '(' || c == '[' || c == '<') {
      ++depth;
    } else if (c == ')' || c == ']' || (c == '>' && params[i - 1] != '-')) {
      --depth;
    } else if (depth == 0 && c == ',') {
      start = i + 1;
    } else if (depth == 0 && c == ':' && start != std::string_view::npos) {
      auto name = llvm::StringRef(params.substr(start, i - start)).trim();
      name.consume_front("mut ");
      names += name.trim().str() + ", ";
      start = std::string_view::npos;
    }
  }
  return names;
}

bool Converter::VisitCXXConstructorDecl(clang::CXXConstructorDecl *decl) {
  if (!IsConvertedConstructor(decl)) {
    return false;
  }
  ScopedValue push_fn(curr_function_, decl);

  std::string params;
  {
    Buffer buf(*this);
    ConvertFunctionParameters(decl);
    params = std::move(buf).str();
  }
  auto name = GetCtorName(decl);
  NoteDefinition(std::format("{}::{}", GetRecordName(decl->getParent()), name));
  for (auto *init : decl->inits()) {
    NoteReferences(init->getInit());
  }
  NoteReferences(decl->getBody());
  StrCat(AccessSpecifierAsString(decl->getAccess()));
  if (GetVirtualBaseFields(decl->getParent()).empty()) {
    StrCat(std::format("{} fn {}({}, {})", keyword_unsafe_, name,
                       GetConstructorSelf(), params));
  } else {
    // Only the constructor of a complete object constructs its virtual bases.
    StrCat(std::format(
        "{0} fn {1}({2}, {3}) {{ Self::{1}_base(this, true, {4}) }} {5} {0} "
        "fn {1}_base({2}, __complete: bool, {3})",
        keyword_unsafe_, name, GetConstructorSelf(), params,
        GetParameterNames(params), AccessSpecifierAsString(decl->getAccess())));
  }
  {
    PushBrace brace(*this);
    ConvertCXXConstructorBody(decl);
  }

  return false;
}

void Converter::ConvertCXXConstructorBody(clang::CXXConstructorDecl *decl) {
  EmitFunctionPreamble(decl);
  if (ConstructsDefaultValue(decl)) {
    StrCat(IsEmptyClass(decl->getParent())
               ? "_ = <Self as Default>::default();"
               : "this.write(<Self as Default>::default());");
    return;
  }
  if (auto *try_stmt = clang::dyn_cast<clang::CXXTryStmt>(decl->getBody())) {
    ConvertTry(try_stmt, decl);
    return;
  }
  EmitConstructorInit(decl);
  ConvertBodyStmts(decl->getBody());
}

// The members that a constructor initialized are destroyed if it throws.
void Converter::EmitUnwindGuard(const std::string &destroy) {
  if (CatchesExceptions()) {
    EmitDestroyGuard("_unwind", "UnwindGuard", destroy);
  }
}

void Converter::EmitDestroyGuard(std::string_view name, std::string_view guard,
                                 const std::string &destroy) {
  StrCat(std::format("let {} = ::libcc2rs::{}::new({{ let this = this.clone(); "
                     "move || {{ {} }} }});",
                     name, guard, destroy));
}

void Converter::EmitMemberGuards(const clang::CXXRecordDecl *decl) {
  auto fields = FieldsToDestroy(decl);
  for (auto *field : llvm::reverse(fields)) {
    EmitDestroyGuard("_member", "ScopeGuard", DestroyMember(field));
  }
}

// The elements of an array that are constructed are destroyed if the
// constructor of another throws.
bool Converter::EmitElementsGuard(clang::QualType element_type,
                                  const std::string &first,
                                  const std::string &element) {
  if (!CatchesExceptions() || !TypeNeedsDestruction(element_type)) {
    return false;
  }
  StrCat(std::format("let mut _elements = ::libcc2rs::ElementsGuard::new({{ "
                     "let __first = {}; move |__i| {{ {} }} }});",
                     first,
                     element.empty()
                         ? DestroyElement("__first", "__i")
                         : std::format("let __p = {}; {}", element,
                                       DestroyElement("__p", "0"))));
  return true;
}

std::string Converter::DestroyElement(std::string_view first,
                                      std::string_view index) const {
  return std::format(
      "Destructible::destroy(ReferenceBinding::bind_lvalue({}.add({})));",
      first, index);
}

void Converter::EmitConstructorInit(clang::CXXConstructorDecl *decl) {
  // Only the definition has the initializers.
  auto *definition_or_null = decl->getDefinition();
  assert(definition_or_null);
  decl = clang::cast<clang::CXXConstructorDecl>(definition_or_null);
  if (decl->isDelegatingConstructor()) {
    auto *init = (*decl->init_begin())->getInit();
    if (BuildsInStorage(init)) {
      base_constructor_arg_ = "__complete";
      ConstructInPlace(init, GetDelegatingReceiver());
      base_constructor_arg_ = nullptr;
      if (TypeNeedsDestruction(ctx_.getCanonicalTagType(decl->getParent()))) {
        EmitUnwindGuard(DestroyObject());
      }
      return;
    }
    StrCat("this.write");
    {
      PushParen paren(*this);
      Convert((*decl->init_begin())->getInit());
    }
    StrCat(token::kSemiColon);
    return;
  }
  EmitConstructorFieldInits(decl);
}

// The list that gives a union its active member.
static clang::InitListExpr *GetUnionInitList(clang::Expr *init) {
  auto *list = clang::dyn_cast_or_null<clang::InitListExpr>(
      init ? init->IgnoreImplicit() : nullptr);
  auto *record = list ? list->getType()->getAsRecordDecl() : nullptr;
  return record && record->isUnion() && IsUserDefinedDecl(record) &&
                 list->getInitializedFieldInUnion() && list->getNumInits() == 1
             ? list
             : nullptr;
}

void Converter::EmitConstructorFieldInits(clang::CXXConstructorDecl *decl) {
  const auto *record_decl = decl->getParent();
  if (record_decl->isUnion()) {
    EmitUnionConstructorInit(decl);
    return;
  }
  // The virtual tables are those of the class from the construction of its
  // bases on.
  bool sets_vptrs = true;
  for (const auto *field : GetVirtualBaseFields(record_decl)) {
    auto name = GetNamedDeclAsString(field);
    auto pointer = GetNamedDeclAsString(GetVirtualBasePointer(field));
    StrCat(ConvertConstructorFieldWrite(
        pointer, std::format("VirtualBase::init({}, __complete, {})",
                             GetFieldPlacementReceiver(name),
                             GetVirtualBase(GetDelegatingReceiver(), field))));
  }
  auto storages = GetPackedBitStorages(record_decl);
  auto clear_storage = [&](const clang::FieldDecl *before) {
    for (const auto &storage : storages) {
      if (storage.before == before) {
        StrCat(ConvertConstructorFieldWrite(
            storage.name, std::format("[0; {}]", storage.size)));
      }
    }
  };
  for (const auto *field : GetAllFields(record_decl)) {
    if (sets_vptrs && !GetBaseOfField(field)) {
      EmitVPtrWrites(record_decl);
      sets_vptrs = false;
    }
    clear_storage(field);
    auto field_name = GetNamedDeclAsString(field);
    auto *init = GetFieldInitializer(decl, field);
    if (auto *inherited =
            clang::dyn_cast_or_null<clang::CXXInheritedCtorInitExpr>(init)) {
      init = BuildInheritedConstruct(*sema_, decl, inherited);
    }
    auto receiver = GetFieldPlacementReceiver(field_name);
    if (IsEmptyBase(field)) {
      receiver = GetFieldAs(field, std::format("(*this).{}", field_name));
      if (!init || !BuildsInStorage(init)) {
        // There is nothing to write.
        std::string value;
        {
          Buffer buf(*this);
          ConvertFieldInit(field, init);
          value = std::move(buf).str();
        }
        if (init && init->HasSideEffects(ctx_)) {
          StrCat(std::format("_ = {};", value));
        }
        if (llvm::is_contained(FieldsToDestroy(record_decl), field)) {
          EmitUnwindGuard(DestroyMember(field));
        }
        continue;
      }
    }
    if (GetVirtualBasePointer(field)) {
      if (init) {
        StrCat("if __complete");
        PushBrace brace(*this);
        ConstructBase(record_decl, field, init,
                      GetVirtualBase(GetDelegatingReceiver(), field));
      }
      if (llvm::is_contained(FieldsToDestroy(record_decl), field)) {
        EmitUnwindGuard(DestroyMember(field));
      }
      continue;
    }
    if (init && GetBaseOfField(field) &&
        !GetVirtualBaseFields(field->getType()->getAsCXXRecordDecl()).empty()) {
      ConstructBase(record_decl, field, init, receiver);
    } else if (init && BuildsInStorage(init)) {
      ConstructInPlace(init, receiver);
    } else if (auto *list = GetUnionInitList(init)) {
      EmitUnionInit(field->getType(), list->getInitializedFieldInUnion(),
                    list->getInit(0),
                    std::format("({})", GetFieldPlacementReceiver(field_name)),
                    [&](const std::string &value) {
                      return ConvertConstructorFieldWrite(field_name, value);
                    });
    } else {
      std::string value;
      std::string declarations;
      {
        ScopedValue scope(initializer_temporaries_, &declarations);
        ScopedValue borrows(borrows_, false);
        Buffer buf(*this);
        ConvertFieldInit(field, init);
        value = std::move(buf).str();
        // A copy of another field gives it back before the write.
        if (borrows_ && init &&
            (ReferencesThis(init) || IsDefaultInitWithThis(init))) {
          value = std::format("{{ {} }}", value);
        }
      }
      auto write = field->isBitField()
                       ? WriteBitFieldOf("this", field, value)
                       : ConvertConstructorFieldWrite(field_name, value);
      StrCat(declarations.empty()
                 ? write
                 : std::format("{{ {}{} }}", declarations, write));
    }
    if (llvm::is_contained(FieldsToDestroy(record_decl), field)) {
      EmitUnwindGuard(DestroyMember(field));
    }
  }
  if (sets_vptrs) {
    EmitVPtrWrites(record_decl);
  }
  clear_storage(nullptr);
}

// Constructs a base of an object of class record, or of a base of one, which
// shares its virtual bases.
void Converter::ConstructBase(const clang::CXXRecordDecl *record,
                              const clang::FieldDecl *field, clang::Expr *init,
                              const std::string &receiver) {
  for (auto *shared :
       GetVirtualBaseFields(field->getType()->getAsCXXRecordDecl())) {
    for (auto *own : GetVirtualBaseFields(record)) {
      if (ctx_.hasSameUnqualifiedType(own->getType(), shared->getType())) {
        StrCat(std::format("({}).write({});",
                           GetFieldReceiver(std::format("({})", receiver),
                                            GetNamedDeclAsString(
                                                GetVirtualBasePointer(shared))),
                           GetVirtualBase(GetDelegatingReceiver(), own)));
      }
    }
  }
  base_constructor_arg_ = "false";
  ConvertFullExpression(
      [&] { BuildOrWriteIntoStorage(field->getType(), init, receiver); });
  StrCat(token::kSemiColon);
  base_constructor_arg_ = nullptr;
}

std::string Converter::GetVirtualBase(const std::string &object,
                                      const clang::FieldDecl *field) {
  return std::format("(*{}).{}", object,
                     GetNamedDeclAsString(GetVirtualBasePointer(field)));
}

std::string
Converter::ConvertConstructorFieldWrite(const std::string &field_name,
                                        const std::string &value) {
  return std::format("(&raw mut (*this).{}).write({});", field_name, value);
}

// An assignment changes the virtual bases that the class names, but not the
// pointers to them.
void Converter::EmitNotAssigned(const clang::FieldDecl *field) {
  if (!GetMemberwiseMethods(GetRecordOfField(field)).empty()) {
    StrCat("#[not_assigned]");
  }
}

bool Converter::VisitFieldDecl(clang::FieldDecl *decl) {
  if (auto *pointer = GetVirtualBasePointer(decl);
      pointer && EmitsReprCForRecords()) {
    EmitNotAssigned(decl);
    VisitFieldDecl(pointer);
    if (!IsDirectBase(decl)) {
      EmitNotAssigned(decl);
    }
  }
  auto access_spec = AccessSpecifierAsString(decl->getAccess());
  auto field_name = GetNamedDeclAsString(decl);
  StrCat(access_spec, std::move(field_name), token::kColon);
  if (GetVirtualBasePointer(decl)) {
    StrCat("VirtualBase<");
    Convert(decl->getType());
    StrCat('>');
  } else if (EmitsReprCForRecords() && IsObjectInUnion(decl)) {
    StrCat("::std::mem::ManuallyDrop<");
    Convert(decl->getType());
    StrCat('>');
  } else if (IsEmptyBase(decl)) {
    StrCat("EmptyBase<");
    Convert(decl->getType());
    StrCat('>');
  } else {
    Convert(decl->getType());
  }
  StrCat(token::kComma);
  return false;
}

void Converter::ConvertDeclContext(clang::DeclContext *decl) {
  for (auto *child : decl->decls()) {
    if (IsInMainFile(child) || !decl_ids_.contains(GetID(child))) {
      ConvertNamespaceMember(child);
    }
  }
}

void Converter::ConvertNamespaceMember(clang::Decl *decl) {
  if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
      var && var->isImplicit()) {
    VisitVarDecl(var);
  } else {
    Convert(decl);
  }
}

bool Converter::VisitNamespaceDecl(clang::NamespaceDecl *decl) {
  ConvertDeclContext(decl);
  return false;
}

bool Converter::VisitLinkageSpecDecl(clang::LinkageSpecDecl *decl) {
  ConvertDeclContext(decl);
  return false;
}

bool Converter::VisitTypedefDecl([[maybe_unused]] clang::TypedefDecl *decl) {
  return false;
}

bool Converter::VisitTypeAliasDecl(clang::TypeAliasDecl *) { return false; }

bool Converter::VisitTypeAliasTemplateDecl(clang::TypeAliasTemplateDecl *) {
  return false;
}

bool Converter::VisitStaticAssertDecl(clang::StaticAssertDecl *decl) {
  auto *assert_expr = decl->getAssertExpr();
  if (assert_expr->isValueDependent()) {
    return false;
  }
  std::string condition;
  if (assert_expr->getType()->isBooleanType() &&
      IsRustConstEvaluableExpr(assert_expr)) {
    condition = ToString(assert_expr);
  } else {
    // The program compiles.
    condition = keyword::kTrue;
  }
  StrCat(std::format("const _: () = assert!({}{});", condition,
                     GetAssertMessageAsString(assert_expr, ctx_)));
  return false;
}

bool Converter::VisitConceptDecl(clang::ConceptDecl *) { return false; }

static bool IsaSemiColonStmt(const clang::Stmt *stmt) {
  switch (stmt->getStmtClass()) {
  case clang::Stmt::IfStmtClass:
  case clang::Stmt::WhileStmtClass:
  case clang::Stmt::DoStmtClass:
  case clang::Stmt::ForStmtClass:
  case clang::Stmt::CompoundStmtClass:
  case clang::Stmt::CXXForRangeStmtClass:
  case clang::Stmt::CaseStmtClass:
  case clang::Stmt::DefaultStmtClass:
    return false;
  default:
    return true;
  }
}

// Whether the statement only names an object, like `object;`.
bool Converter::IsDiscardedObject(const clang::Stmt *stmt) const {
  auto *expr = clang::dyn_cast_or_null<clang::Expr>(stmt);
  return expr && expr->isGLValue() &&
         (expr->getType()->isRecordType() || expr->getType()->isArrayType()) &&
         !expr->HasSideEffects(ctx_);
}

bool Converter::Convert(clang::Stmt *stmt) {
  if (IsDiscardedObject(stmt)) {
    return false;
  }
  PushExprKind push(*this, ExprKind::Void);
  bool exited_visit = false;
  if (stmt &&
      (clang::isa<clang::Expr>(stmt) || clang::isa<clang::ReturnStmt>(stmt))) {
    ConvertFullExpression([&] { exited_visit = TraverseStmt(stmt); });
  } else {
    exited_visit = TraverseStmt(stmt);
  }
  if (stmt && IsaSemiColonStmt(stmt)) {
    StrCat(token::kSemiColon);
  }
  return exited_visit;
}

void Converter::ConvertBody(clang::Stmt *body) {
  PushBrace brace(*this);
  ConvertBodyStmts(body);
}

void Converter::ConvertBodyStmts(clang::Stmt *body) {
  auto *compound = clang::dyn_cast_or_null<clang::CompoundStmt>(body);
  if (!compound) {
    ConvertBodyStmt(body);
    return;
  }
  if (IsGotoBlock(compound)) {
    ConvertGotoBlock(compound);
    return;
  }
  for (auto *child : compound->body()) {
    ConvertBodyStmt(child);
  }
}

void Converter::ConvertBodyStmt(clang::Stmt *stmt) {
  // A statement may be converted more than once.
  auto [it, inserted] = split_chains_.try_emplace(stmt, stmt);
  if (inserted) {
    it->second = SplitCallChain(ctx_, curr_function_, stmt);
  }
  auto *split = it->second;
  if (split != stmt) {
    // Whose last statement is this one.
    PushBrace brace(*this);
    for (auto *child : clang::cast<clang::CompoundStmt>(split)->body()) {
      Convert(child);
    }
    return;
  }
  Convert(stmt);
}

bool Converter::VisitCompoundStmt(clang::CompoundStmt *stmt) {
  ConvertBody(stmt);
  return false;
}

bool Converter::VisitDeclStmt(clang::DeclStmt *stmt) {
  for (auto *decl : stmt->decls()) {
    if (clang::isa<clang::UsingEnumDecl>(decl)) {
      continue;
    }
    auto *var = clang::dyn_cast<clang::VarDecl>(decl);
    if (clang::isa<clang::TagDecl>(decl) || (var && var->isStaticLocal())) {
      {
        Buffer buf(*this);
        bool is_first = var && !globals_.contains(GetNamedDeclAsString(var));
        if (var && var->isImplicit()) {
          // The object of an anonymous union.
          VisitVarDecl(var);
        } else {
          Convert(decl);
        }
        if (is_first && HasStaticGuard(var)) {
          ConvertStaticGuard(var);
        }
        hoisted_records_ += std::move(buf).str();
      }
      if (var) {
        ConvertStaticLocalInit(var);
      }
      continue;
    }
    if (var && IsAliasOfInit(ctx_, var)) {
      continue;
    }
    if (var && var->isLocalExternDecl()) {
      continue;
    }
    if (var && var->isImplicit()) {
      VisitVarDecl(var);
    } else {
      Convert(decl);
    }
    StrCat(token::kSemiColon);
  }
  return false;
}

void Converter::HoistLocalClasses(const clang::Stmt *stmt) {
  if (!stmt) {
    return;
  }
  if (auto *decls = clang::dyn_cast<clang::DeclStmt>(stmt)) {
    for (auto *decl : decls->decls()) {
      if (clang::isa<clang::CXXRecordDecl>(decl)) {
        Buffer buf(*this);
        Convert(decl);
        hoisted_records_ += std::move(buf).str();
      }
    }
  }
  for (auto *child : stmt->children()) {
    HoistLocalClasses(child);
  }
}

bool Converter::VisitReturnStmt(clang::ReturnStmt *stmt) {
  ScopedValue return_value(return_value_, stmt->getRetValue());
  auto return_type = curr_function_->getReturnType();
  if (auto *var = stmt->getNRVOCandidate(); var && IsReturnedVariable(var)) {
    if (TypeNeedsDestruction(return_type)) {
      StrCat(std::format("_returned_{}.release();", GetNamedDeclAsString(var)));
    }
    ConvertReturn(nullptr);
    StrCat(token::kSemiColon);
    return false;
  }
  if (auto *value = stmt->getRetValue(); value && UsesReturnSlot(return_type)) {
    InitializeReturnSlot(return_type, value);
    ConvertReturn(nullptr);
    StrCat(token::kSemiColon);
    return false;
  }
  if (!return_type->isVoidType()) {
    HoistMaterializedTempBindings hoist_temps(*this);
    ConvertReturn([&] {
      // C has functions that return no value, which the caller can't use.
      if (!stmt->getRetValue()) {
        StrCat(GetDefaultAsString(return_type));
        return;
      }
      bool bind = IsReferenceToObject(return_type);
      if (bind) {
        StrCat(GetReferenceMarker(return_type->isRValueReferenceType()),
               "::bind");
        // The temporary dies in the block that makes the pointer to it, as the
        // Rust reference to it would, if the block weren't of a pointer type.
        auto *value = stmt->getRetValue();
        if (auto *cleanups = clang::dyn_cast<clang::ExprWithCleanups>(value)) {
          value = cleanups->getSubExpr();
        }
        if (clang::isa<clang::MaterializeTemporaryExpr>(
                value->IgnoreParens())) {
          auto pointee = return_type->getPointeeType();
          StrCat(std::format("::<{}>", ToString(ctx_.getPointerType(pointee))));
        }
      }
      PushParen paren(*this, bind);
      ConvertVarInit(return_type, stmt->getRetValue());
    });
  } else {
    Convert(stmt->getRetValue());
    StrCat(token::kSemiColon);
    ConvertReturn(nullptr);
    StrCat(token::kSemiColon);
  }
  return false;
}

void Converter::ConvertReturn(llvm::function_ref<void()> value) {
  if (destructor_block_ && destructor_block_ == curr_function_ &&
      !(try_body_ && try_body_->function == curr_function_)) {
    StrCat("break '__body");
    return;
  }
  StrCat(keyword::kReturn);
  if (try_body_ && try_body_->function == curr_function_) {
    try_body_->returns = true;
    StrCat("::libcc2rs::Flow::Return");
    PushParen paren(*this);
    value ? value() : StrCat("()");
  } else if (value) {
    value();
  }
}

bool Converter::VisitCXXTryStmt(clang::CXXTryStmt *stmt) {
  // That of a destructor throws its exceptions again.
  auto *dtor =
      clang::dyn_cast_or_null<clang::CXXDestructorDecl>(curr_function_);
  ConvertTry(stmt, dtor && dtor->getBody() == stmt ? curr_function_ : nullptr);
  return false;
}

void Converter::EmitFlowArms(const TryBody &body, std::string_view variant) {
  auto arm = [&](std::string_view flow, llvm::function_ref<void()> convert) {
    StrCat(std::format("{}(::libcc2rs::Flow::{}) => {{", variant, flow));
    convert();
    StrCat(token::kSemiColon);
    StrCat('}');
  };
  if (body.returns) {
    arm("Return(__value)", [&] { ConvertReturn([&] { StrCat("__value"); }); });
  }
  if (body.breaks) {
    arm("Break", [&] { VisitBreakStmt(nullptr); });
  }
  if (body.continues) {
    arm("Continue", [&] { VisitContinueStmt(nullptr); });
  }
  for (size_t i = 0; i < body.gotos.size(); ++i) {
    arm(std::format("Goto({})", i), [&] { ConvertGoto(body.gotos[i]); });
  }
}

void Converter::ConvertTry(clang::CXXTryStmt *stmt,
                           clang::FunctionDecl *function) {
  TryBody body{.function = curr_function_, .stmt = stmt};
  std::string body_as_string;
  {
    ScopedValue in_try(try_body_, &body);
    ScopedValue break_try(break_try_, &body);
    ScopedValue continue_try(continue_try_, &body);
    Buffer buf(*this);
    if (auto *ctor =
            clang::dyn_cast_or_null<clang::CXXConstructorDecl>(function)) {
      EmitConstructorInit(ctor);
    }
    // The members are destroyed before the handlers.
    if (auto *dtor =
            clang::dyn_cast_or_null<clang::CXXDestructorDecl>(function)) {
      EmitMemberGuards(dtor->getParent());
    }
    ConvertBodyStmts(stmt->getTryBlock());
    body_as_string = std::move(buf).str();
  }

  std::string names;
  for (unsigned i = 0; i < stmt->getNumHandlers(); ++i) {
    auto type = stmt->getHandler(i)->getCaughtType();
    names += std::format(
        "\"{}\", ",
        type.isNull() ? "..."
                      : GetExceptionTypeName(ctx_, type.getNonReferenceType()));
  }
  if (GetCoroutineBody(curr_function_)) {
    StrCat(std::format("match ::libcc2rs::coroutine::catch::<()>(&[{}], async "
                       "{{ {} {{ {}; ::libcc2rs::Flow::Next }} }}).await",
                       names, keyword_unsafe_, body_as_string));
  } else {
    StrCat(std::format("match ::libcc2rs::catch::<{}>(&[{}], || {} {{ {}; "
                       "::libcc2rs::Flow::Next }})",
                       body.returns ? GetFunctionResultAsString(
                                          curr_function_->getReturnType())
                                    : "()",
                       names, keyword_unsafe_, body_as_string));
  }
  PushBrace arms(*this);
  StrCat("Ok(::libcc2rs::Flow::Next) => {}");
  EmitFlowArms(body, "Ok");
  StrCat("Err(__caught) => {");
  bool any = false;
  for (unsigned i = 0; i < stmt->getNumHandlers(); ++i) {
    auto *handler = stmt->getHandler(i);
    if (auto type = handler->getCaughtType(); type.isNull()) {
      any = true;
    } else {
      type = type.getNonReferenceType().getUnqualifiedType();
      StrCat(std::format("if let Some({}) = __caught.get::<{}>(\"{}\")",
                         kThrownObject,
                         GetUnboxedTypeAsString(ctx_.getPointerType(type)),
                         GetExceptionTypeName(ctx_, type)));
    }
    {
      PushBrace brace(*this);
      auto *var = handler->getExceptionDecl();
      if (var && !var->getIdentifier() && var->getInit() &&
          var->getInit()->HasSideEffects(ctx_)) {
        // The exception is copied even if the program doesn't name the copy.
        var->setDeclName(&ctx_.Idents.get("_copy"));
      }
      if (var && var->getIdentifier()) {
        // The exception isn't caught yet while its object is copied.
        bool may_throw = var->getInit() &&
                         sema_->canThrow(var->getInit()) != clang::CT_Cannot;
        if (may_throw) {
          StrCat("let _noexcept = ::libcc2rs::NoExcept::copying();");
        }
        VisitVarDecl(var);
        if (may_throw) {
          StrCat("drop(_noexcept);");
        }
      }
      ConvertBodyStmts(handler->getHandlerBlock());
      if (function) {
        StrCat("; ::libcc2rs::rethrow();");
      }
    }
    if (!any) {
      StrCat(keyword::kElse);
    }
  }
  if (!any) {
    StrCat("{ unreachable!() }");
  }
  StrCat("} _ => unreachable!(),");
}

bool Converter::VisitCXXThrowExpr(clang::CXXThrowExpr *expr) {
  auto *object = expr->getSubExpr();
  if (!object) {
    StrCat("::libcc2rs::rethrow()");
    MarkFresh();
    return false;
  }
  auto type = object->getType()->getPointeeType();
  EmitFresh(std::format("::libcc2rs::{}({}, \"{}\", [{}])", GetThrowFunction(),
                        ConvertFreshRValue(object),
                        type.getAsString(ctx_.getPrintingPolicy()),
                        GetExceptionConversions(type)));
  return false;
}

// The pointers that a pointer to a pointer converts to by adding const to what
// it leads to, which the pointer itself must then be for the conversion.
static std::vector<clang::QualType>
GetQualifiedPointees(const clang::ASTContext &ctx, clang::QualType pointer) {
  std::vector<clang::QualType> out;
  if (!pointer->isPointerType() || pointer->isFunctionPointerType()) {
    return out;
  }
  auto pointee = pointer->getPointeeType();
  auto add = [&](clang::QualType to) {
    out.push_back(ctx.getPointerType(to).withConst());
  };
  if (!pointee.isConstQualified()) {
    add(pointee.withConst());
  }
  for (auto to : GetQualifiedPointees(ctx, pointee)) {
    add(to);
  }
  return out;
}

std::string Converter::GetExceptionConversions(clang::QualType type) {
  std::string out;
  auto add = [&](clang::QualType to, const std::string &value) {
    out += std::format("(\"{}\", |__p| Box::new({})), ",
                       GetExceptionTypeName(ctx_, to), value);
  };
  add(type, "__p");
  if (type->isNullPtrType()) {
    for (auto pointer : GetCaughtPointers()) {
      add(pointer, AllocateThrownNull(pointer));
    }
    return out;
  }

  // The public bases that aren't ambiguous.
  auto for_each_base =
      [&](const clang::CXXRecordDecl *decl,
          llvm::function_ref<void(clang::QualType, const BasePath &)> f) {
        decl->getDefinition()->forallBases(
            [&](const clang::CXXRecordDecl *base) {
              clang::CXXBasePaths paths;
              if (decl->getDefinition()->isDerivedFrom(base, paths) &&
                  !paths.isAmbiguous(ctx_.getCanonicalTagType(base)) &&
                  // A virtual base may be reached through several classes.
                  llvm::any_of(paths, [](const clang::CXXBasePath &path) {
                    return path.Access == clang::AS_public;
                  })) {
                f(ctx_.getCanonicalTagType(base), GetPathToBase(decl, base));
              }
              return true;
            });
      };
  auto upcast = [&](const std::string &ptr, clang::QualType to,
                    const BasePath &path) {
    return path.empty() ? ptr
                        : ConvertUpcast(ptr, ctx_.getPointerType(to), path);
  };

  if (const auto *decl = type->getAsCXXRecordDecl()) {
    for_each_base(decl, [&](clang::QualType base, const BasePath &path) {
      add(base, upcast("__p", base, path));
    });
    return out;
  }
  if (auto *proto =
          type->isPointerType() || type->isMemberFunctionPointerType()
              ? type->getPointeeType()->getAs<clang::FunctionProtoType>()
              : nullptr;
      proto && proto->isNothrow()) {
    auto function = ctx_.getFunctionTypeWithExceptionSpec(
        clang::QualType(proto, 0), clang::EST_None);
    if (auto *member = type->getAs<clang::MemberPointerType>()) {
      add(ctx_.getMemberPointerType(function, member->getQualifier(),
                                    member->getMostRecentCXXRecordDecl()),
          "__p");
    } else {
      add(ctx_.getPointerType(function), "__p");
    }
  }
  if (auto *member = type->getAs<clang::MemberPointerType>();
      member && type->isMemberDataPointerType() &&
      !type->getPointeeType().isConstQualified()) {
    add(ctx_.getMemberPointerType(type->getPointeeType().withConst(),
                                  member->getQualifier(),
                                  member->getMostRecentCXXRecordDecl()),
        "__p");
  }
  if (!type->isPointerType() || type->isFunctionPointerType()) {
    return out;
  }
  // Pointers convert to those to more qualified types, to bases and to void.
  auto pointee = type->getPointeeType();
  auto add_pointer = [&](clang::QualType to, const std::string &value,
                         bool same) {
    if (pointee.isConstQualified()) {
      to.addConst();
    }
    if (!same) {
      add(ctx_.getPointerType(to),
          ConvertThrownPointer(ctx_.getPointerType(to), value));
    }
    if (!to.isConstQualified()) {
      to.addConst();
      add(ctx_.getPointerType(to),
          ConvertThrownPointer(ctx_.getPointerType(to), value));
    }
  };
  auto value = ReadThrownPointer();
  add_pointer(pointee.getUnqualifiedType(), value, /*same=*/true);
  if (const auto *decl = pointee->getAsCXXRecordDecl();
      decl && decl->hasDefinition()) {
    for_each_base(decl, [&](clang::QualType base, const BasePath &path) {
      add_pointer(base, upcast(value, base, path), /*same=*/false);
    });
  }
  if (!pointee->isVoidType()) {
    add_pointer(ctx_.VoidTy, value, /*same=*/false);
  }
  for (auto to : GetQualifiedPointees(ctx_, pointee)) {
    add_pointer(to, value, /*same=*/false);
  }
  return out;
}

std::string Converter::ReadThrownPointer() { return "(*__p)"; }

std::string Converter::AllocateThrownNull(clang::QualType type) {
  return std::format("Box::into_raw(Box::<{}>::new({}))",
                     GetUnboxedTypeAsString(type), GetDefaultAsString(type));
}

std::string Converter::ConvertThrownPointer(clang::QualType type,
                                            const std::string &value) {
  return std::format("Box::into_raw(Box::new(({}) as {}))", value,
                     GetUnboxedTypeAsString(type));
}

void Converter::InitializeReturnSlot(clang::QualType type, clang::Expr *value) {
  std::string_view slot = "__return";
  if (BuildsInStorage(value)) {
    ConstructInPlace(value, GetReturnSlotReceiver(slot));
    return;
  }
  HoistMaterializedTempBindings hoist_temps(*this);
  StrCat(slot, ".write");
  {
    PushParen paren(*this);
    if (type->isReferenceType()) {
      StrCat(GetReferenceMarker(type->isRValueReferenceType()), "::bind");
    }
    PushParen bind(*this, type->isReferenceType());
    PushBrace borrows(*this, gives_back_borrows_);
    ConvertVarInit(type, value);
  }
  StrCat(token::kSemiColon);
}

bool Converter::VisitGotoStmt(clang::GotoStmt *stmt) {
  ConvertGoto(stmt->getLabel());
  return false;
}

void Converter::ConvertGoto(const clang::LabelDecl *label) {
  // The body of a try block is a closure.
  if (try_body_ && try_body_->function == curr_function_ && try_body_->stmt &&
      !IsInTryBlock(label, try_body_->stmt)) {
    auto &gotos = try_body_->gotos;
    auto it = llvm::find(gotos, label);
    auto index = it - gotos.begin();
    if (it == gotos.end()) {
      gotos.push_back(label);
    }
    StrCat(std::format("return ::libcc2rs::Flow::Goto({})", index));
    return;
  }
  EmitGoto(GetLabelName(label), [&] {
    for (auto *var : llvm::reverse(scoped_objects_)) {
      if (!IsInScope(var, label)) {
        EmitDestroyHoisted(var);
      }
    }
  });
}

void Converter::EmitGoto(std::string_view label,
                         llvm::function_ref<void()> destroy_objects) {
  std::string destructors;
  {
    Buffer buf(*this);
    destroy_objects();
    destructors = std::move(buf).str();
  }
  if (destructors.empty()) {
    StrCat(std::format("goto!('{})", label));
  } else {
    StrCat(std::format("{{ {} goto!('{}); }}", destructors, label));
  }
}

void Converter::ConvertCondition(clang::Expr *cond) {
  ConvertFullExpression([&] { ConvertBoolOperand(cond); });
}

void Converter::ConvertBoolOperand(clang::Expr *operand) {
  PushExprKind push(*this, ExprKind::RValue);
  Convert(NormalizeToBool(operand, ctx_));
}

void Converter::ConvertIfCondition(clang::Expr *cond) {
  ScopedValue scope(borrows_, borrows_);
  ConvertCondition(cond);
}

bool Converter::VisitIfStmt(clang::IfStmt *stmt) {
  if (stmt->isConsteval()) {
    ConvertBody(constant_evaluated_ != stmt->isNegatedConsteval()
                    ? stmt->getThen()
                    : stmt->getElse());
    return false;
  }

  // The variables of the init statement and of the condition are only
  // visible in the if.
  auto *cond_var = stmt->getConditionVariableDeclStmt();
  PushBrace scope(*this, stmt->getInit() || cond_var);
  Convert(stmt->getInit());
  Convert(cond_var);

  clang::Expr::EvalResult constant;
  if (bool taken = false;
      !stmt->getConditionVariable() && !stmt->getCond()->isValueDependent() &&
      stmt->getCond()->EvaluateAsBooleanCondition(taken, ctx_) &&
      stmt->getCond()->EvaluateAsRValue(constant, ctx_) &&
      !constant.HasSideEffects) {
    HoistLocalClasses(taken ? stmt->getElse() : stmt->getThen());
    ConvertBody(taken ? stmt->getThen() : stmt->getElse());
    return false;
  }

  // The branch that is not the likely one, if either is, is cold.
  auto likelihood =
      clang::Stmt::getLikelihood(stmt->getThen(), stmt->getElse());
  auto convert_branch = [&](clang::Stmt *branch, bool cold) {
    PushBrace brace(*this);
    if (cold) {
      StrCat("std::hint::cold_path();");
    }

    if (auto *attributed =
            clang::dyn_cast_or_null<clang::AttributedStmt>(branch)) {
      branch = attributed->getSubStmt();
    }
    if (branch) {
      ConvertBodyStmts(branch);
    }
  };

  StrCat(keyword::kIf);
  ConvertCondition(stmt->getCond());
  convert_branch(stmt->getThen(), likelihood == clang::Stmt::LH_Unlikely);

  if (stmt->hasElseStorage() || likelihood == clang::Stmt::LH_Likely) {
    StrCat(keyword::kElse);
    if (likelihood != clang::Stmt::LH_Likely &&
        clang::isa_and_nonnull<clang::IfStmt>(stmt->getElse())) {
      Convert(stmt->getElse());
    } else {
      convert_branch(stmt->getElse(), likelihood == clang::Stmt::LH_Likely);
    }
  }
  return false;
}

// The path through an unlikely statement is cold.
bool Converter::VisitAttributedStmt(clang::AttributedStmt *stmt) {
  if (clang::Stmt::getLikelihood(stmt) == clang::Stmt::LH_Unlikely) {
    StrCat("std::hint::cold_path();");
  }
  Convert(stmt->getSubStmt());
  return false;
}

bool Converter::VisitWhileStmt(clang::WhileStmt *stmt) {
  ScopedValue break_try(break_try_, nullptr);
  ScopedValue continue_try(continue_try_, nullptr);
  ScopedValue break_goto(break_goto_, "");
  ScopedValue continue_goto(continue_goto_, "");
  ScopedValue break_loop(break_label_, "");
  StrCat("'loop_:");
  ScopedValue no_inc(continue_for_, false);
  if (auto *cond_var = stmt->getConditionVariableDeclStmt()) {
    StrCat(keyword::kLoop);
    PushBrace loop_brace(*this);
    ConvertConditionVariableTest(cond_var, stmt->getCond());
    ConvertBodyStmts(stmt->getBody());
    return false;
  }
  StrCat(keyword::kWhile);
  ConvertCondition(stmt->getCond());
  ConvertBody(stmt->getBody());
  return false;
}

// The condition variable is created and destroyed on each iteration.
void Converter::ConvertConditionVariableTest(clang::DeclStmt *cond_var,
                                             clang::Expr *cond) {
  Convert(cond_var);
  StrCat(keyword::kIf, token::kNot);
  {
    PushParen paren(*this);
    ConvertCondition(cond);
  }
  StrCat("{ break; }");
}

bool Converter::VisitDoStmt(clang::DoStmt *stmt) {
  ScopedValue break_try(break_try_, nullptr);
  ScopedValue continue_try(continue_try_, nullptr);
  ScopedValue break_goto(break_goto_, "");
  ScopedValue continue_goto(continue_goto_, "");
  ScopedValue break_loop(break_label_, "");
  const char *control_var = "__do_while";
  StrCat(keyword::kLet, "mut", control_var, token::kAssign, keyword::kTrue,
         token::kSemiColon);
  StrCat("'loop_:", keyword::kWhile, control_var, "||");
  {
    PushParen paren(*this);
    ConvertCondition(stmt->getCond());
  }
  {
    PushBrace loop_brace(*this);
    StrCat(control_var, token::kAssign, keyword::kFalse, token::kSemiColon);
    ScopedValue no_inc(continue_for_, false);
    ConvertBodyStmts(stmt->getBody());
  }
  return false;
}

bool Converter::VisitForStmt(clang::ForStmt *stmt) {
  ScopedValue break_try(break_try_, nullptr);
  ScopedValue continue_try(continue_try_, nullptr);
  ScopedValue break_goto(break_goto_, "");
  ScopedValue continue_goto(continue_goto_, "");
  ScopedValue break_loop(break_label_, stmt->getInc() ? "'loop_" : "");
  // The variables of the init statement are only visible in the for.
  PushBrace scope(*this, stmt->getInit() &&
                             clang::isa<clang::DeclStmt>(stmt->getInit()));
  Convert(stmt->getInit());
  StrCat("'loop_:");
  auto *cond_var = stmt->getConditionVariableDeclStmt();
  if (cond_var) {
    StrCat(keyword::kLoop);
  } else {
    StrCat(keyword::kWhile);
    if (stmt->getCond() == nullptr) {
      StrCat("true");
    } else {
      ConvertCondition(stmt->getCond());
    }
  }
  {
    PushBrace brace(*this);
    if (cond_var) {
      ConvertConditionVariableTest(cond_var, stmt->getCond());
    }
    {
      ScopedValue inc(continue_for_, stmt->getInc() != nullptr);
      // Leaving the body, including via continue, destroys its locals before
      // the increment. The condition variable stays alive through the
      // increment.
      if (continue_for_) {
        StrCat("'for_body:");
      }
      PushBrace body(*this, continue_for_);
      ConvertBodyStmts(stmt->getBody());
    }
    Convert(stmt->getInc());
    StrCat(token::kSemiColon);
  }
  return false;
}

bool Converter::VisitCXXForRangeStmt(clang::CXXForRangeStmt *stmt) {
  ScopedValue break_try(break_try_, nullptr);
  ScopedValue continue_try(continue_try_, nullptr);
  ScopedValue break_goto(break_goto_, "");
  ScopedValue continue_goto(continue_goto_, "");
  // The operators of the iterators of the program are called directly.
  // So are the additions for rows of variable length.
  bool calls_operators =
      ExprHasUserDefinedDecl(stmt->getCond()) ||
      ExprHasUserDefinedDecl(stmt->getInc()) ||
      clang::isa<clang::CompoundAssignOperator>(stmt->getInc()->IgnoreParens());
  ScopedValue break_loop(break_label_, calls_operators ? "'loop_" : "");
  PushBrace scope(*this);
  Convert(stmt->getInit());
  Convert(stmt->getRangeStmt());
  Convert(stmt->getBeginStmt());
  Convert(stmt->getEndStmt());
  if (calls_operators) {
    StrCat("'loop_:", keyword::kWhile);
    ConvertCondition(stmt->getCond());
    PushBrace brace(*this);
    {
      ScopedValue inc(continue_for_, true);
      StrCat("'for_body:");
      PushBrace body(*this);
      Convert(stmt->getLoopVarStmt());
      ConvertBodyStmts(stmt->getBody());
    }
    Convert(stmt->getInc());
    StrCat(token::kSemiColon);
    return false;
  }
  auto bind = [&](clang::DeclStmt *decl_stmt, std::string_view method) {
    auto *var = clang::cast<clang::VarDecl>(decl_stmt->getSingleDecl());
    auto *ref =
        clang::DeclRefExpr::Create(ctx_, {}, {}, var, false, var->getLocation(),
                                   var->getType(), clang::VK_LValue);
    return std::format("({}).{}()", ConvertFreshPointer(ref), method);
  };
  StrCat("'loop_:");
  StrCat(keyword::kFor, '_', keyword::kIn, "Iterator::new(",
         bind(stmt->getBeginStmt(), "bind_lvalue"), token::kComma,
         bind(stmt->getEndStmt(), "bind_lvalue_const"), ')');
  {
    PushBrace brace(*this);
    ScopedValue no_inc(continue_for_, false);
    Convert(stmt->getLoopVarStmt());
    ConvertBodyStmts(stmt->getBody());
  }
  return false;
}

bool Converter::VisitBreakStmt([[maybe_unused]] clang::BreakStmt *stmt) {
  if (break_try_) {
    break_try_->breaks = true;
    StrCat("return ::libcc2rs::Flow::Break");
    return false;
  }
  if (!break_goto_.empty()) {
    EmitGoto(break_goto_, [&] { DestroyHoisted(break_scope_); });
    return false;
  }
  StrCat(keyword::kBreak, break_label_);
  return false;
}

bool Converter::VisitContinueStmt([[maybe_unused]] clang::ContinueStmt *stmt) {
  if (continue_try_) {
    continue_try_->continues = true;
    StrCat("return ::libcc2rs::Flow::Continue");
    return false;
  }
  if (!continue_goto_.empty()) {
    EmitGoto(continue_goto_, [&] { DestroyHoisted(continue_scope_); });
    return false;
  }
  if (continue_for_) {
    StrCat(keyword::kBreak, "'for_body");
  } else {
    StrCat(keyword::kContinue, "'loop_");
  }
  return false;
}

bool Converter::Convert(clang::Expr *expr,
                        std::optional<clang::QualType> implicit_convert_to) {
  if (expr && expr == opaque_) {
    opaque_ = nullptr;
    ScopedValue names_type(names_null_type_, true);
    EmitFresh(
        std::format("::std::hint::black_box({})", ConvertFreshRValue(expr)));
    return false;
  }
  if (expr && implicit_convert_to) {
    auto to = *implicit_convert_to;
    if (NeedsImplicitPointeeCast(*this, expr, to)) {
      // A new object is allocated of the pointee type instead, as a pointer
      // to an object of another type may not own it.
      if (auto *alloc =
              clang::dyn_cast<clang::CXXNewExpr>(expr->IgnoreParenImpCasts());
          alloc && !alloc->isArray() && to->isPointerType() &&
          alloc->getAllocatedType()->isScalarType()) {
        ScopedValue pointee(new_pointee_, std::optional(to->getPointeeType()));
        return Convert(expr);
      }
      StrCat(ConvertPointeeCast(ToString(expr), expr, to));
      return false;
    }
    auto from =
        IgnoreTransparentStdCall(ctx_, expr)->IgnoreImplicit()->getType();
    if (NeedsImplicitScalarCast(ctx_, from, to)) {
      std::string str;
      {
        Buffer buf(*this);
        {
          PushParen inner(*this, Mapper::Contains(ctx_, expr));
          Convert(expr);
        }
        str = std::move(buf).str();
      }
      StrCat(ConvertScalarCast(std::move(str), from, to));
      return false;
    }
  }
  computed_expr_type_ = ComputedExprType::Unknown;
  ScopedValue inline_args(inline_temporaries_,
                          inline_temporaries_ && !IsUserCall(ctx_, expr));
  bool result = TraverseStmt(expr);
  if (expr && computed_expr_type_ == ComputedExprType::Unknown) {
    expr->dump();
    assert(false && "computed_expr_type_ not set");
  }
  return result;
}

bool Converter::VisitExprWithCleanups(clang::ExprWithCleanups *expr) {
  if (ForwardsStorage(expr, expr->getSubExpr())) {
    Convert(expr->getSubExpr());
    return false;
  }
  ConvertFullExpression([&] {
    auto start = rs_code_->size();
    Convert(expr->getSubExpr());
    // The object that is copied, or the pointer that a reference is bound to,
    // may be of a temporary, which ends with the block.
    bool copies_object = isRValue() && expr->getType()->isRecordType() &&
                         !TypeIsCopyable(expr->getType());
    bool copies_pointer = isAddrOf() && !*keyword_unsafe_;
    if ((copies_object || copies_pointer) && !isFresh() &&
        !full_expression_temporaries_->empty()) {
      rs_code_->insert(start, "(");
      EmitFresh(").clone()");
    }
  });
  return false;
}

void Converter::ConvertFullExpression(llvm::function_ref<void()> convert) {
  ScopedValue inline_args(inline_temporaries_, false);
  ScopedValue outlive(temporaries_outlive_block_, false);
  std::string declarations;
  ScopedValue scope(full_expression_temporaries_, &declarations);
  auto start = rs_code_->size();
  convert();
  if (!declarations.empty()) {
    rs_code_->insert(start, "{ " + declarations);
    StrCat('}');
  }
}

void Converter::ConvertInFullExpression(llvm::function_ref<void()> convert) {
  if (full_expression_temporaries_) {
    convert();
  } else {
    ConvertFullExpression(convert);
  }
}

bool Converter::VisitMaterializeTemporaryExpr(
    clang::MaterializeTemporaryExpr *expr) {
  // A temporary bound to a reference variable lives as long as the variable.
  bool extended = IsExtendedTemporary(expr);
  // A consuming conversion moves the temporary into its result instead.
  if (isFreshRValue() || (!extended && !full_expression_temporaries_ &&
                          !(isAddrOf() && initializer_temporaries_))) {
    return true;
  }
  if (!isAddrOf()) {
    if (isLValue()) {
      EmitPointee(std::format("({})", ConvertFreshPointer(expr)),
                  expr->getType(), /*fresh=*/true);
      return false;
    }
    if (!expr->getType().isDestructedType() &&
        !GetTemporaryPlacementInitializer(ctx_, expr, expr->getType())) {
      return true;
    }
    StrCat(DerefPtrExpr(ConvertFreshPointer(expr), expr->getType()));
    SetValueFreshness(expr->getType());
    return false;
  }
  EmitFresh(CreateTemporary(expr, ctx_.getLValueReferenceType(expr->getType()))
                .Expression());
  return false;
}

std::string Converter::ConvertScalarCast(std::string str, clang::QualType from,
                                         clang::QualType to) {
  if (GetUnsafeTypeAsString(from) == GetUnsafeTypeAsString(to)) {
    return str;
  }
  if (from->isAnyComplexType() || to->isAnyComplexType()) {
    MarkFresh();
    return std::format("<{} as ::libcc2rs::CastFrom<{}>>::cast_from({})",
                       GetUnsafeTypeAsString(to), GetUnsafeTypeAsString(from),
                       str);
  }

  Buffer buf(*this);
  {
    PushParen paren(*this);
    StrCat(str);
    ConvertCast(to, from);
  }
  MarkFresh();
  return std::move(buf).str();
}

std::string Converter::ConvertPointeeCast(std::string str,
                                          const clang::Expr *from,
                                          clang::QualType to) {
  if (auto *member = to->getAs<clang::MemberPointerType>()) {
    MarkFresh();
    return std::format("({}).convert::<{} {}>(0)", str, keyword_unsafe_,
                       GetMemberFunctionTypeAsString(member));
  }
  auto pointee = GetExprPointee(ctx_, from, to);
  if (to->isFunctionReferenceType()) {
    to = ctx_.getPointerType(to->getPointeeType());
  }
  if (to->isFunctionPointerType()) {
    return std::format("std::mem::transmute::<{}, {}>({})",
                       ToString(ctx_.getPointerType(pointee)), ToString(to),
                       str);
  }
  if (to->getPointeeType().isConstQualified()) {
    pointee = pointee.withConst();
  }
  auto target = GetUnsafeTypeAsString(to->getPointeeType());
  if (to->isReferenceType() && !isAddrOf()) {
    return std::format("*(&raw {} {}).cast::<{}>()",
                       pointee.isConstQualified() ? "const" : "mut", str,
                       target);
  }
  MarkFresh();
  return std::format("({} as {}).cast::<{}>()", str,
                     GetUnsafeTypeAsString(ctx_.getPointerType(pointee)),
                     target);
}

void Converter::ConvertVariadicArg(clang::Expr *arg) {
  PushExprKind push(*this, ExprKind::RValue);
  ScopedValue names_type(names_null_type_, true);
  Convert(arg);
  if (arg->getType()->isFunctionPointerType()) {
    StrCat(".map_or(::std::ptr::null_mut(), |f| f as *mut ::libc::c_void)");
  }
}

void Converter::ConvertVAArgCall(clang::CallExpr *expr) {
  if (IsBuiltinVaStart(expr)) {
    StrCat(ConvertLValue(expr->getArg(0)->IgnoreImpCasts()),
           "= __args.as_ptr()");
    return;
  }
  if (IsBuiltinVaEnd(expr)) {
    // Only the side effects of its operand are left.
    if (expr->getArg(0)->HasSideEffects(ctx_)) {
      auto *operand = expr->getArg(0)->IgnoreParenImpCasts();
      while (auto *deref = clang::dyn_cast<clang::UnaryOperator>(operand)) {
        if (deref->getOpcode() != clang::UO_Deref) {
          break;
        }
        operand = deref->getSubExpr()->IgnoreParenImpCasts();
      }
      StrCat("let _ =", ConvertFreshRValue(operand));
    }
    return;
  }
  if (IsBuiltinVaCopy(expr)) {
    StrCat(ConvertLValue(expr->getArg(0)->IgnoreImpCasts()), '=',
           ToString(expr->getArg(1)->IgnoreImpCasts()), ".clone()");
    return;
  }
}

bool Converter::VisitCallExpr(clang::CallExpr *expr) {
  // The parameters have types.
  ScopedValue names_type(names_null_type_, false);
  if ((IsReturnSlotCall(expr) || IsSlotRuleCall(expr)) &&
      ConvertInBlockStorage(expr)) {
    return false;
  }
  if (ConvertSpecialCall(expr) || ConvertAtomicBuiltin(expr) ||
      ConvertCompilerBuiltin(expr)) {
    return false;
  }
  std::optional<TempMaterializationCtx> temps;
  std::string str;
  {
    Buffer buf(*this);
    temps = ConvertCallExpr(expr);
    str = std::move(buf).str();
  }
  if (*keyword_unsafe_ && UsesCancellation()) {
    str = AddCancellationPoint(expr, std::move(str));
  }
  if (!isVoid() && CallReturnsReferenceMarker(expr)) {
    str = GetReferredObjectPointer(std::format("({})", str),
                                   GetReturnTypeOfFunction(expr));
  }
  EmitCallResult(expr, std::move(str), temps ? &*temps : nullptr);
  return false;
}

std::string Converter::AddCancellationPoint(clang::CallExpr *expr,
                                            std::string call) {
  auto *callee = expr->getDirectCallee();
  if (!callee || !IsCancellationPoint(callee) || IsUserDefinedDecl(callee)) {
    return call;
  }
  if (callee->getName().starts_with("pthread_cond_")) {
    auto cond = ConvertFreshRValue(expr->getArg(0));
    return std::format("libcc2rs::cancellable_wait({}, || unsafe {{ {} }})",
                       cond, call);
  }
  return std::format("libcc2rs::cancellable(|| unsafe {{ {} }})", call);
}

// Whether the processor has a feature of x86 with the given name of clang.
static std::string ConvertFeatureCheck(llvm::StringRef feature) {
  auto all = [](std::initializer_list<llvm::StringRef> features) {
    std::string str;
    for (auto name : features) {
      str += (str.empty() ? "" : " && ") + ConvertFeatureCheck(name);
    }
    return str;
  };
  if (feature == "x86-64") {
    return "true";
  }
  if (feature == "x86-64-v2") {
    return all({"cx16", "popcnt", "sse3", "ssse3", "sse4.1", "sse4.2"});
  }
  if (feature == "x86-64-v3") {
    return all({"x86-64-v2", "avx", "avx2", "bmi", "bmi2", "f16c", "fma",
                "lzcnt", "movbe"});
  }
  if (feature == "x86-64-v4") {
    return all({"x86-64-v3", "avx512f", "avx512bw", "avx512cd", "avx512dq",
                "avx512vl"});
  }
  // Those with other names in Rust.
  auto name = llvm::StringSwitch<llvm::StringRef>(feature)
                  .Case("bmi", "bmi1")
                  .Case("crc32", "sse4.2")
                  .Case("cx16", "cmpxchg16b")
                  .Case("cx8", "cmpxchg8b")
                  .Case("pclmul", "pclmulqdq")
                  .Case("rdrnd", "rdrand")
                  .Default(feature);
  static const llvm::StringSet<> known = {"adx",
                                          "aes",
                                          "avx",
                                          "avx2",
                                          "avx512bf16",
                                          "avx512bitalg",
                                          "avx512bw",
                                          "avx512cd",
                                          "avx512dq",
                                          "avx512f",
                                          "avx512fp16",
                                          "avx512ifma",
                                          "avx512vbmi",
                                          "avx512vbmi2",
                                          "avx512vl",
                                          "avx512vnni",
                                          "avx512vp2intersect",
                                          "avx512vpopcntdq",
                                          "avxvnni",
                                          "bmi1",
                                          "bmi2",
                                          "cmpxchg16b",
                                          "cmpxchg8b",
                                          "f16c",
                                          "fma",
                                          "fxsr",
                                          "gfni",
                                          "lzcnt",
                                          "mmx",
                                          "movbe",
                                          "pclmulqdq",
                                          "popcnt",
                                          "rdrand",
                                          "rdseed",
                                          "rtm",
                                          "sha",
                                          "sse",
                                          "sse2",
                                          "sse3",
                                          "sse4.1",
                                          "sse4.2",
                                          "sse4a",
                                          "ssse3",
                                          "tbm",
                                          "vaes",
                                          "vpclmulqdq",
                                          "xsave",
                                          "xsavec",
                                          "xsaveopt",
                                          "xsaves"};
  return known.contains(name)
             ? std::format("::std::arch::is_x86_feature_detected!(\"{}\")",
                           name.str())
             : "false";
}

bool Converter::ConvertCompilerBuiltin(clang::CallExpr *expr) {
  auto *callee = expr->getDirectCallee();
  if (!callee || !callee->getBuiltinID()) {
    return false;
  }
  auto name = callee->getName();
  if (name == "__builtin_coro_frame") {
    EmitFresh(CloneCapture("__frame").empty() ? "__frame" : "__frame.clone()");
    return true;
  }
  if (name == "__builtin_assume" || name == "__assume") {
    // Its operand isn't evaluated.
    StrCat("()");
    MarkFresh();
    return true;
  }
  if (name == "__builtin_frame_address" &&
      expr->getArg(0)->isNullPointerConstant(
          ctx_, clang::Expr::NPC_NeverValueDependent) &&
      *keyword_unsafe_) {
    EmitFresh("{ let __frame = 0_u8; (&raw const __frame).cast_mut()"
              ".cast::<::libc::c_void>() }");
    return true;
  }
  if (name == "__builtin_frame_address" || name == "__builtin_return_address") {
    // Null, as after the last frame that is known.
    EmitFresh(*keyword_unsafe_ ? "::std::ptr::null_mut::<::libc::c_void>()"
                               : GetDefaultAsString(expr->getType()));
    return true;
  }
  if (name == "__builtin_extract_return_addr" ||
      name == "__builtin_frob_return_addr") {
    Convert(expr->getArg(0));
    return true;
  }
  if (name == "__builtin_prefetch") {
    StrCat(
        std::format("{{ let _ = {}; }}", ConvertFreshRValue(expr->getArg(0))));
    MarkFresh();
    return true;
  }
  if (name == "__rdtsc" || name == "__builtin_ia32_rdtsc") {
    EmitFresh(std::format("(::libcc2rs::simd!(_rdtsc()) as {})",
                          GetUnsafeTypeAsString(expr->getType())));
    return true;
  }
  if (name == "__builtin_ia32_pause") {
    EmitFresh("::std::hint::spin_loop()");
    return true;
  }
  if (name == "__builtin_cpu_init") {
    EmitFresh("0");
    return true;
  }
  if (name == "__builtin_cpu_supports") {
    auto *feature = clang::cast<clang::StringLiteral>(
        expr->getArg(0)->IgnoreParenImpCasts());
    EmitFresh(std::format("(({}) as {})",
                          ConvertFeatureCheck(feature->getString()),
                          GetUnsafeTypeAsString(expr->getType())));
    return true;
  }
  if (name == "__builtin_launder") {
    EmitFresh(ConvertFreshRValue(expr->getArg(0)));
    return true;
  }
  if (name == "__builtin_addressof") {
    auto *object = expr->getArg(0);
    if (object->getType()->isArrayType()) {
      Convert(clang::UnaryOperator::Create(
          ctx_, object, clang::UO_AddrOf,
          ctx_.getPointerType(object->getType()), clang::VK_PRValue,
          clang::OK_Ordinary, expr->getExprLoc(), false,
          clang::FPOptionsOverride()));
      return true;
    }
    EmitFresh(ConvertFreshPointer(object));
    return true;
  }
  if (name == "__builtin_clear_padding") {
    ConvertClearPadding(expr->getArg(0));
    return true;
  }
  if (name == "__builtin_assume_aligned") {
    auto *pointer = expr->getArg(0);
    auto pointee = pointer->getType()->getPointeeType();
    if (!pointee->isVoidType()) {
      pointer = clang::ImplicitCastExpr::Create(
          ctx_,
          ctx_.getPointerType(
              ctx_.getQualifiedType(ctx_.VoidTy, pointee.getQualifiers())),
          clang::CK_BitCast, pointer, nullptr, clang::VK_PRValue,
          clang::FPOptionsOverride());
    }
    EmitFresh(
        ConvertFreshRValue(pointer) +
        (*keyword_unsafe_ && pointee.isConstQualified() ? ".cast_mut()" : ""));
    return true;
  }
  if (IsAllocaCall(expr)) {
    auto *size = expr->getArg(0);
    bool is_usize = GetUnsafeTypeAsString(size->getType()) == "usize";
    EmitFresh(
        std::format("__frame.alloca{}({}{})", *keyword_unsafe_ ? "_unsafe" : "",
                    ConvertFreshRValue(size), is_usize ? "" : " as usize"));
    return true;
  }
  if (!name.consume_front("__builtin_") || !name.consume_back("_overflow")) {
    return false;
  }
  // The type of the operands is part of the name of some.
  llvm::StringRef operation;
  for (llvm::StringRef op : {"add", "sub", "mul"}) {
    if (name.contains(op)) {
      operation = op;
    }
  }
  if (operation.empty()) {
    return false;
  }
  // The operands no longer borrow the object that is written.
  StrCat(std::format("::libcc2rs::{}_overflow{}({}, {}, {})", operation.str(),
                     *keyword_unsafe_ ? "_unsafe" : "",
                     ConvertAtomicOperand(expr->getArg(0), {}),
                     ConvertAtomicOperand(expr->getArg(1), {}),
                     ConvertFreshPointer(expr->getArg(2))));
  MarkFresh();
  return true;
}

bool Converter::CallReturnsReferenceMarker(const clang::CallExpr *expr) const {
  return !Mapper::Contains(ctx_, expr) &&
         IsReferenceToObject(GetReturnTypeOfFunction(expr));
}

// Emits a constant that has no translation, like std::is_same<T, U>::value.
void Converter::EmitConstant(const clang::APValue &value,
                             clang::QualType type) {
  if (type->isBooleanType()) {
    return EmitBoolLiteral(!value.getInt().isZero());
  }
  type = type.getUnqualifiedType();
  auto name = GetUnboxedTypeAsString(type);
  if (value.isInt()) {
    return EmitFresh(
        std::format("({} as {})", llvm::toString(value.getInt(), 10), name));
  }
  const auto &number = value.getFloat();
  if (number.isFinite()) {
    return EmitFresh(
        std::format("({} as {})", std::string(GetNumAsString(number)), name));
  }
  EmitFresh(std::format("({}{}::{})", number.isNegative() ? "-" : "", name,
                        number.isNaN() ? "NAN" : "INFINITY"));
}

// The generic functions of <stdbit.h>, and those of the compiler like
// __builtin_clzg.
bool Converter::ConvertBitQuery(clang::CallExpr *expr) {
  auto *callee = expr->getDirectCallee();
  if (!callee || !callee->getBuiltinID() || !callee->getIdentifier()) {
    return false;
  }
  auto name = callee->getName();
  bool is_stdc =
      name.consume_front("__builtin_stdc_") || name.consume_front("stdc_");
  if (is_stdc) {
    for (llvm::StringRef suffix : {"_uc", "_us", "_ui", "_ul", "_ull"}) {
      if (name.consume_back(suffix)) {
        break;
      }
    }
  } else if (name != "__builtin_clzg" && name != "__builtin_ctzg" &&
             name != "__builtin_popcountg") {
    return false;
  }
  auto type = expr->getArg(0)->getType();
  auto width = ctx_.getIntWidth(type);
  auto padding = ctx_.getTypeSize(type) - width;
  auto x = ConvertFreshRValue(expr->getArg(0));
  if (type->isBooleanType()) {
    padding = 0;
    width = 8;
    x = std::format("({} as u8)", x);
  }
  auto leading_zeros =
      padding ? std::format("({}.leading_zeros() - {})", x, padding)
              : std::format("{}.leading_zeros()", x);
  auto leading_ones = padding
                          ? std::format("({} << {}).leading_ones()", x, padding)
                          : std::format("{}.leading_ones()", x);
  auto trailing_zeros =
      padding ? std::format("{}.trailing_zeros().min({})", x, width)
              : std::format("{}.trailing_zeros()", x);
  auto position = [&](const std::string &count) {
    return std::format("(({} + 1) % {})", count, width + 1);
  };
  std::string value;
  if (name == "leading_zeros") {
    value = leading_zeros;
  } else if (name == "leading_ones") {
    value = leading_ones;
  } else if (name == "trailing_zeros") {
    value = trailing_zeros;
  } else if (name == "trailing_ones") {
    value = std::format("{}.trailing_ones()", x);
  } else if (name == "first_leading_zero") {
    value = position(leading_ones);
  } else if (name == "first_leading_one") {
    value = position(leading_zeros);
  } else if (name == "first_trailing_zero") {
    value = position(std::format("{}.trailing_ones()", x));
  } else if (name == "first_trailing_one") {
    value = position(trailing_zeros);
  } else if (name == "count_ones" || name == "__builtin_popcountg") {
    value = std::format("{}.count_ones()", x);
  } else if (name == "count_zeros") {
    value = std::format("({} - {}.count_ones())", width, x);
  } else if (name == "bit_width") {
    value = std::format("({} - {})", width, leading_zeros);
  } else if (name == "has_single_bit") {
    EmitFresh(std::format("{}.is_power_of_two()", x));
    return true;
  } else if (name == "bit_floor") {
    EmitFresh(
        std::format("{}.checked_ilog2().map_or(0, |bit| (1 as {}) << bit)", x,
                    GetUnsafeTypeAsString(type)));
    return true;
  } else if (name == "bit_ceil") {
    value = std::format("{}.checked_next_power_of_two().unwrap_or(0)", x);
    EmitFresh(padding ? TruncateToBitInt(type, value) : value);
    return true;
  } else if (name == "__builtin_clzg" || name == "__builtin_ctzg") {
    value = name == "__builtin_clzg" ? leading_zeros : trailing_zeros;
    if (expr->getNumArgs() > 1) {
      EmitFresh(std::format("(match {} as i32 {{ {} => {}, count => count }})",
                            value, width, ConvertFreshRValue(expr->getArg(1))));
      return true;
    }
  } else {
    return false;
  }
  EmitFresh(
      std::format("({} as {})", value, GetUnsafeTypeAsString(expr->getType())));
  return true;
}

// The builtin functions of clang on each element of vectors, or on a scalar,
// and those that combine the elements of a vector.
bool Converter::ConvertElementwiseCall(clang::CallExpr *expr) {
  auto *callee = expr->getDirectCallee();
  if (!callee || !callee->getBuiltinID()) {
    return false;
  }
  auto name = callee->getName();
  bool reduces = name.consume_front("__builtin_reduce_");
  if (!reduces && !name.consume_front("__builtin_elementwise_")) {
    return false;
  }
  auto type = expr->getArg(0)->getType();
  auto *vector = type->getAs<clang::VectorType>();
  auto element = vector ? vector->getElementType() : type;
  bool is_float = element->isRealFloatingType();
  llvm::StringRef value =
      llvm::StringSwitch<llvm::StringRef>(name)
          .Cases({"max", "maxnum"}, is_float ? "x.max(y)" : "Ord::max(x, y)")
          .Cases({"min", "minnum"}, is_float ? "x.min(y)" : "Ord::min(x, y)")
          .Case("add", "x.wrapping_add(y)")
          .Case("mul", "x.wrapping_mul(y)")
          .Case("and", "x & y")
          .Case("or", "x | y")
          .Case("xor", "x ^ y")
          .Cases({"in_order_fadd", "assoc_fadd"}, "x + y")
          .Case("abs", is_float ? "x.abs()" : "x.wrapping_abs()")
          .Case("ceil", "x.ceil()")
          .Case("floor", "x.floor()")
          .Case("trunc", "x.trunc()")
          .Case("round", "x.round()")
          .Cases({"rint", "nearbyint", "roundeven"}, "x.round_ties_even()")
          .Case("sqrt", "x.sqrt()")
          .Case("sin", "x.sin()")
          .Case("cos", "x.cos()")
          .Case("tan", "x.tan()")
          .Case("asin", "x.asin()")
          .Case("acos", "x.acos()")
          .Case("atan", "x.atan()")
          .Case("sinh", "x.sinh()")
          .Case("cosh", "x.cosh()")
          .Case("tanh", "x.tanh()")
          .Case("exp", "x.exp()")
          .Case("exp2", "x.exp2()")
          .Case("log", "x.ln()")
          .Case("log2", "x.log2()")
          .Case("log10", "x.log10()")
          .Case("atan2", "x.atan2(y)")
          .Case("pow", "x.powf(y)")
          .Case("fmod", "x % y")
          .Case("copysign", "x.copysign(y)")
          .Case("fma", "x.mul_add(y, z)")
          .Case("add_sat", "x.saturating_add(y)")
          .Case("sub_sat", "x.saturating_sub(y)")
          .Case("popcount", "x.count_ones() as _")
          .Case("bitreverse", "x.reverse_bits()")
          .Default("");
  if (value.empty()) {
    ReportUnsupported("the function " + callee->getName());
    return true;
  }
  std::vector<std::string> args;
  for (auto *arg : expr->arguments()) {
    args.push_back(ConvertFreshRValue(arg));
  }
  if (reduces) {
    auto lanes = std::format("({}).lanes.into_iter()", args[0]);
    EmitFresh(
        args.size() > 1
            ? std::format("{}.fold({}, |x, y| {})", lanes, args[1], value.str())
            : std::format("{}.reduce(|x, y| {}).unwrap()", lanes, value.str()));
    return true;
  }
  auto element_type = GetUnsafeTypeAsString(element);
  auto params = llvm::StringRef("x, y, z").take_front(3 * args.size() - 2);
  auto closure =
      std::format("|[{}]: [{}; {}]| -> {} {{ {} }}", params.str(), element_type,
                  args.size(), element_type, value.str());
  EmitFresh(std::format(
      "{}([{}], {})", vector ? "::libcc2rs::Vector::each" : "::libcc2rs::apply",
      llvm::join(args, ", "), closure));
  return true;
}

// Whether the function is declared by a header for the instructions of x86,
// like <immintrin.h>, and isn't one that cpp2rust/library defines.
static bool IsSimdFunction(const clang::FunctionDecl *decl) {
  if (!decl || !decl->getIdentifier() || !decl->getName().starts_with("_")) {
    return false;
  }
  const auto &src_mgr = decl->getASTContext().getSourceManager();
  auto loc = src_mgr.getExpansionLoc(decl->getLocation());
  auto file = src_mgr.getFilename(loc);
  return src_mgr.isInSystemHeader(loc) &&
         llvm::sys::path::filename(file).contains("intrin") &&
         !decl->getName().starts_with("__builtin");
}

// Those functions are the ones with the same names in std::arch. Constant
// arguments are literals, as they may be constant parameters.
bool Converter::ConvertSimdCall(clang::CallExpr *expr) {
  auto *callee = expr->getDirectCallee();
  if (!IsSimdFunction(callee)) {
    return false;
  }
  std::string name = llvm::StringSwitch<llvm::StringRef>(callee->getName())
                         .Case("__crc32b", "_mm_crc32_u8")
                         .Case("__crc32w", "_mm_crc32_u16")
                         .Case("__crc32d", "_mm_crc32_u32")
                         .Case("__crc32q", "_mm_crc32_u64")
                         .Default(callee->getName())
                         .str();
  std::vector<std::string> args;
  for (auto *arg : expr->arguments()) {
    auto type = arg->getType();
    if (type->isVectorType()) {
      if (ctx_.getTypeSize(type) < 128) {
        ReportUnsupported("the vectors of MMX");
        return true;
      }
      args.push_back(std::format("({}).into()", ConvertFreshRValue(arg)));
      continue;
    }
    clang::Expr::EvalResult result;
    if (type->isIntegerType() && arg->EvaluateAsInt(result, ctx_)) {
      args.push_back(llvm::toString(result.Val.getInt(), 10));
      continue;
    }
    args.push_back(std::format("({}) as _", ConvertFreshRValue(arg)));
  }
  // _MM_FROUND_NO_EXC has no effect on these, and Rust rejects it.
  static const llvm::Regex kToHalf("^_mm(256)?_(maskz?_)?cvt(_round)?ps_ph$");
  if (int mode = 0;
      kToHalf.match(name) && llvm::to_integer(args.back(), mode, 10)) {
    args.back() = std::to_string(mode & 7);
  }
  // The count of a shift is a constant parameter in Rust.
  static const llvm::Regex kShift(
      "^(_mm[0-9]*(_maskz?)?_s[lr][la])i(_epi(16|32|64))$");
  llvm::SmallVector<llvm::StringRef> parts;
  if (!args.empty() && args.back().ends_with(" as _") &&
      kShift.match(name, &parts)) {
    name = (parts[1] + parts[3]).str();
    args.back() =
        std::format("::libcc2rs::simd!(_mm_cvtsi32_si128({}))", args.back());
  }
  auto call =
      std::format("::libcc2rs::simd!({}({}))", name, llvm::join(args, ", "));
  auto type = expr->getType();
  if (type->isVectorType()) {
    call = std::format("::libcc2rs::Vector::from({})", call);
  } else if (!type->isVoidType()) {
    call = std::format("({} as {})", call, GetUnsafeTypeAsString(type));
  }
  EmitFresh(call);
  return true;
}

// The object of a destructor call that has nothing to do, which is evaluated
// for its side effects, e.g., `data[--size].~T()` with an int.
void Converter::ConvertUndestroyedObject(clang::Expr *object, bool is_arrow) {
  if (object->HasSideEffects(ctx_)) {
    StrCat(std::format("_ = {}", is_arrow || object->isPRValue()
                                     ? ConvertFreshRValue(object)
                                     : ConvertFreshPointer(object)));
  }
  MarkFresh();
}

bool Converter::ConvertSpecialCall(clang::CallExpr *expr) {
  if (ConvertReplacedAllocation(expr)) {
    return true;
  }
  if (IsConstantEvaluatedQuery(expr)) {
    EmitBoolLiteral(constant_evaluated_);
    return true;
  }
  if (expr->getBuiltinCallee() == clang::Builtin::BI__builtin_complex) {
    EmitFresh(std::format("::libcc2rs::Complex::new({}, {})",
                          ConvertFreshRValue(expr->getArg(0)),
                          ConvertFreshRValue(expr->getArg(1))));
    return true;
  }
  if (IsStdDecl(expr->getDirectCallee(), "to_underlying")) {
    auto type = expr->getType();
    auto loc = expr->getBeginLoc();
    Convert(clang::CStyleCastExpr::Create(
        ctx_, type, clang::VK_PRValue, clang::CK_IntegralCast,
        expr->getArg(0)->IgnoreParenImpCasts(), nullptr,
        clang::FPOptionsOverride(), ctx_.getTrivialTypeSourceInfo(type, loc),
        loc, loc));
    return true;
  }
  if (ConvertBitQuery(expr) || ConvertElementwiseCall(expr) ||
      ConvertSimdCall(expr)) {
    return true;
  }
  if (constant_evaluated_) {
    if (auto value = GetCompileTimeResult(ctx_, expr)) {
      EmitConstant(*value, expr->getType());
      return true;
    }
  }
  if (auto value = GetLibraryConstant(ctx_, expr)) {
    EmitConstant(*value, expr->getType());
    return true;
  }

  if (auto index = GetSetjmpIndex(expr)) {
    EmitFresh(std::format("__jumps.set{}({}, {})",
                          *keyword_unsafe_ ? "_unsafe" : "", *index,
                          ConvertFreshRValue(expr->getArg(0))));
    return true;
  }

  if (IsBuiltinVaStart(expr) || IsBuiltinVaEnd(expr) || IsBuiltinVaCopy(expr)) {
    ConvertVAArgCall(expr);
    MarkFresh();
    return true;
  }

  // See rules/pair/library.h.
  if (auto *callee = expr->getDirectCallee(); callee && IsPairInPlace(callee)) {
    auto receiver = in_place_.receiver;
    PushBrace brace(*this);
    for (unsigned i = 0; i < expr->getNumArgs(); ++i) {
      auto type = callee->getParamDecl(i)->getType();
      if (type->isReferenceType()) {
        // The members are those of the rule, which aren't pointers.
        std::string value;
        {
          Buffer buf(*this);
          ConvertVarInit(type, expr->getArg(i));
          value = std::move(buf).str();
        }
        StrCat(std::format(
            "({}).write({}::bind({}));", GetPairMemberReceiver(receiver, i),
            type->isLValueReferenceType() ? "LvalueRef" : "RvalueRef", value));
        continue;
      }
      BuildOrWriteIntoStorage(type, expr->getArg(i),
                              GetPairMemberReceiver(receiver, i));
      StrCat(token::kSemiColon);
    }
    return true;
  }

  // p->~T() on a scalar only evaluates p.
  if (auto *pseudo = clang::dyn_cast<clang::CXXPseudoDestructorExpr>(
          expr->getCallee()->IgnoreParenImpCasts())) {
    ConvertUndestroyedObject(pseudo->getBase(), pseudo->isArrow());
    return true;
  }

  // So it does when T has nothing to destruct.
  if (auto *dtor = clang::dyn_cast_or_null<clang::CXXDestructorDecl>(
          expr->getCalleeDecl());
      dtor &&
      !TypeNeedsDestruction(ctx_.getCanonicalTagType(dtor->getParent()))) {
    auto *member =
        clang::cast<clang::MemberExpr>(expr->getCallee()->IgnoreParens());
    ConvertUndestroyedObject(member->getBase(), member->isArrow());
    return true;
  } else if (dtor && (!IsUserDefinedDecl(dtor) || !dtor->isUserProvided())) {
    auto *member =
        clang::cast<clang::MemberExpr>(expr->getCallee()->IgnoreParens());
    auto *base = member->getBase();
    auto object = member->isArrow() ? ConvertFreshRValue(base)
                                    : ConvertFreshPointer(base);
    if (GetCalledMethodName(dtor, member) != GetMethodName(dtor)) {
      StrCat(std::format("{}::destroy_virtual(LvalueRef::bind({}))",
                         GetRecordSpelling(dtor->getParent()), object));
    } else {
      StrCat(std::format(
          "Destructible::destroy(ReferenceBinding::bind_lvalue({}))", object));
    }
    MarkFresh();
    return true;
  }

  if (IsStdBitCast(expr)) {
    EmitBitCast(expr->getArg(0), expr->getType());
    return true;
  }

  if (auto conversion = clang::dyn_cast_or_null<clang::CXXConversionDecl>(
          expr->getCalleeDecl());
      conversion && conversion->getParent()->isLambda()) {
    ConvertLambdaToFunctionPointer(clang::cast<clang::CXXMemberCallExpr>(expr)
                                       ->getImplicitObjectArgument(),
                                   conversion);
    return true;
  }

  if (IsTransparentStdCall(ctx_, expr)) {
    // The call only returns its argument, e.g., `++it` of an output iterator.
    if (isVoid() && !expr->getArg(0)->HasSideEffects(ctx_)) {
      EmitFresh("()");
      return true;
    }
    Convert(expr->getArg(0));
    return true;
  }

  // The remaining calls are converted as rules say, if there is one.
  if (Mapper::Contains(ctx_, expr)) {
    return false;
  }

  if (IsImplicitAssignmentCall(expr)) {
    auto *call = clang::cast<clang::CXXMemberCallExpr>(expr);
    auto *object = call->getImplicitObjectArgument();
    if (object->getType()->isPointerType()) {
      object = clang::UnaryOperator::Create(
          ctx_, object, clang::UO_Deref, object->getType()->getPointeeType(),
          clang::VK_LValue, clang::OK_Ordinary, object->getBeginLoc(),
          /*CanOverflow=*/false, clang::FPOptionsOverride());
    }
    ConvertAssignment(object, call->getArg(0), "=");
    return true;
  }

  if (auto *opcall = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
      opcall && !IsUserOperatorCall(opcall) &&
      !AsLambdaOperatorCall(opcall->getDirectCallee())) {
    ConvertCXXOperatorCallExpr(opcall);
    return true;
  }
  return false;
}

bool Converter::ExprMapsValueToPointer(const clang::CallExpr *expr) const {
  return Mapper::Contains(ctx_, expr) && !expr->getType()->isPointerType() &&
         RuleRegistry::MapsToPointer(ctx_, expr->getType()) &&
         !RuleRegistry::ReturnsPointerToValue(ctx_, expr);
}

// Whether the object that the reference refers to would be moved
// out of it by the block of the temporaries.
bool Converter::IsCopiedInBlock(const clang::CallExpr *expr,
                                const TempMaterializationCtx *temps) {
  return temps && !temps->temporary_bindings.empty() &&
         expr->getType()->isRecordType() &&
         (!TypeIsCopyable(expr->getType()) ||
          RuleRegistry::MapsToRefcountPointer(ctx_, expr->getType()));
}

void Converter::EmitCallResult(clang::CallExpr *expr, std::string str,
                               const TempMaterializationCtx *temps) {
  bool deref = (GetReturnTypeOfFunction(expr)->isReferenceType() ||
                (temps && IsReferenceType(expr))) &&
               !isAddrOf() && !isVoid() && !ExprMapsValueToPointer(expr) &&
               !RuleRegistry::ReturnsObject(ctx_, expr);
  // The dereference is in the block of the temporaries, so they are still
  // alive, as is the read of a field of the result.
  if (deref && !(temps && Mapper::IsRefExpr(ctx_, expr))) {
    Buffer buf(*this);
    EmitDeref(std::move(str), expr->getType());
    str = std::move(buf).str();
  }
  if (deref && DeferTemporaries(expr, temps)) {
    StrCat(str);
  } else if (deref && temps && !temps->temporary_bindings.empty() &&
             Mapper::IsRefExpr(ctx_, expr) && full_expression_temporaries_) {
    // The temporaries live through the full expression, and so the place is
    // reached through a pointer to it, as a place in their block is not one.
    StrCat(std::format(
        "(*{})",
        temps->Wrap(std::format(
            "&raw {} {}", expr->getType().isConstQualified() ? "const" : "mut",
            str))));
  } else {
    if (deref && IsCopiedInBlock(expr, temps)) {
      str = std::format("({}).clone()", str);
    }
    StrCat(temps ? temps->Wrap(std::move(str)) : str);
  }
  if (deref) {
    SetValueFreshness(expr->getType());
  } else if (!temps || !IsPassThroughRule(expr)) {
    MarkFresh();
  }
}

void Converter::ConvertLambdaToFunctionPointer(
    clang::Expr *lambda, const clang::CXXConversionDecl *conversion) {
  EmitLambdaFunctionPointer(AsLambdaClass(lambda->getType()),
                            AsLambdaCallOperator(conversion));
}

void Converter::EmitLambdaFunctionPointer(const clang::CXXRecordDecl *lambda,
                                          clang::CXXMethodDecl *call_operator) {
  StrCat("Some");
  PushParen paren(*this);
  ConvertLambdaClosure(lambda, call_operator);
  MarkFresh();
}

std::string Converter::ConvertCalledLambda(clang::Expr *callee) {
  return ConvertRValue(callee);
}

void Converter::ConvertLambdaCall(clang::CallExpr *expr,
                                  const clang::CXXRecordDecl *lambda) {
  StrCat(ConvertCalledLambda(GetCallee(expr)));
  if (lambda->isGenericLambda()) {
    auto call_operator = expr->getDirectCallee();
    auto proto = call_operator->getType()->castAs<clang::FunctionProtoType>();
    StrCat(std::format(".spec::<{}>({})", ConvertFunctionPointerType(proto),
                       GetLambdaSpecializationIndex(call_operator)));
  }
  StrCat(".call");
}

void Converter::EmitFnPtrCall(clang::CallExpr *expr) {
  auto callee = GetCallee(expr);
  if (auto lambda = AsLambdaClass(callee->getType())) {
    ConvertLambdaCall(expr, lambda);
    return;
  }
  if (IsMemberFunctionCallee(callee)) {
    StrCat(ConvertRValue(callee), ".call");
    return;
  }
  {
    PushParen paren(*this);
    Convert(callee);
  }
  StrCat(".unwrap()");
}

std::string Converter::GetFunctionRefName(const clang::FunctionDecl *fn_decl) {
  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(fn_decl)) {
    if (method->isStatic()) {
      return std::format("{}::{}", GetRecordName(method->getParent()),
                         GetMethodName(method));
    }
    if (method->isExplicitObjectMemberFunction()) {
      return std::format("{}::{}", GetUFCSName(method), GetMethodName(method));
    }
  }
  if (IsForeignFunction(fn_decl)) {
    return GetForeignFunction(fn_decl);
  }
  return Mapper::MapFunctionName(ctx_, fn_decl);
}

void Converter::ConvertFunctionToFunctionPointer(
    const clang::FunctionDecl *fn_decl) {
  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(fn_decl);
      method && method->isLambdaStaticInvoker()) {
    EmitLambdaFunctionPointer(method->getParent(),
                              AsLambdaCallOperator(method));
    return;
  }
  EmitFunctionPointer(GetFunctionRefName(fn_decl), GetPrototype(fn_decl));
}

void Converter::EmitFunctionPointer(const std::string &name,
                                    const clang::FunctionProtoType *proto) {
  EmitFresh(std::format("Some({} as {} {})", name, keyword_unsafe_,
                        ConvertFunctionPointerType(proto)));
}

Converter::CallInfo Converter::CollectCallInfo(clang::CallExpr *expr) {
  using Kind = CallArg::Kind;

  CallInfo info;
  info.expr = expr;
  auto callee = GetCallee(expr);
  unsigned arg_begin = 0;
  if (auto op_call = llvm::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
    if (auto method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(
            op_call->getDirectCallee());
        method && !method->isExplicitObjectMemberFunction()) {
      arg_begin = 1;
    }
  }

  auto decl = expr->getCalleeDecl();
  const auto *function = decl ? decl->getAsFunction() : nullptr;
  if (function && !function->hasPrototype() && function->getDefinition()) {
    function = function->getDefinition();
  }
  const clang::FunctionProtoType *proto = nullptr;
  if (!function) {
    auto callee_ty = callee->getType().getDesugaredType(ctx_);
    if (auto ptr_ty = callee_ty->getAs<clang::PointerType>()) {
      proto = GetPrototype(ctx_, ptr_ty->getPointeeType());
    }
  }
  if (!function && !proto) {
    llvm::report_fatal_error(
        "Either function decl or function prototype should be known");
  }

  unsigned num_args = expr->getNumArgs() - arg_begin;
  unsigned num_named_params =
      function ? function->getNumParams() : proto->getNumParams();
  info.is_variadic = function ? function->isVariadic() : proto->isVariadic();
  info.is_fn_ptr_call =
      !function || AsLambdaClass(callee->getType()) ||
      clang::isa<clang::SubstNonTypeTemplateParmExpr>(
          clang::IgnoreExprNodes(callee, clang::IgnoreParensSingleStep,
                                 clang::IgnoreImplicitCastsSingleStep));
  info.is_libc_passthrough = RuleRegistry::IsLibcPassthrough(ctx_, expr);
  info.has_list_of_variadic_args =
      !info.is_libc_passthrough &&
      (!function || info.is_fn_ptr_call || !IsForeignFunction(function));

  for (unsigned i = 0; i < num_named_params && i < num_args; ++i) {
    auto *arg = expr->getArg(i + arg_begin);
    if (auto *default_arg = clang::dyn_cast<clang::CXXDefaultArgExpr>(arg)) {
      EnterDefaultExpr(default_arg);
      arg = default_arg->getExpr();
    }
    CallArg ca{
        .param_name =
            function && !function->getParamDecl(i)->getName().empty()
                ? ('_' + GetNamedDeclAsString(function->getParamDecl(i)))
                : ("_arg" + std::to_string(i)),
        .param_type = function ? function->getParamDecl(i)->getType()
                               : proto->getParamType(i),
        .expr = arg,
        .kind = (IsLiteral(arg) || info.is_libc_passthrough) ? Kind::Inline
                                                             : Kind::Hoisted,
    };
    bool is_materialize = clang::isa<clang::MaterializeTemporaryExpr>(arg);
    if (UsesReturnSlot(ca.param_type)) {
      ca.kind = Kind::Materialized;
    } else if (is_materialize && ca.param_type->isReferenceType()) {
      ca.kind = Kind::Materialized;
    } else if (is_materialize) {
      ca.kind = Kind::Inline;
    }
    info.args.push_back(std::move(ca));
  }

  // The function must not use those that a call without a prototype leaves out.
  for (unsigned i = num_args; function && i < num_named_params; ++i) {
    auto type = function->getParamDecl(i)->getType();
    info.args.push_back({.param_name = "_arg" + std::to_string(i),
                         .param_type = type,
                         .expr = new (ctx_) clang::ImplicitValueInitExpr(type),
                         .kind = Kind::Inline});
  }

  if (info.is_variadic) {
    for (unsigned i = num_named_params; i < num_args; ++i) {
      info.variadic_args.push_back(expr->getArg(i + arg_begin));
    }
  }

  static constexpr llvm::StringLiteral kListFunctions[] = {
      "asprintf", "dprintf",  "fprintf", "fscanf", "printf",
      "scanf",    "snprintf", "sprintf", "sscanf"};
  info.passes_long_double =
      info.is_libc_passthrough && info.is_variadic && function &&
      llvm::is_contained(kListFunctions, function->getName()) &&
      llvm::any_of(info.variadic_args, [](const clang::Expr *arg) {
        auto type = arg->getType();
        return (type->isPointerType() ? type->getPointeeType() : type)
            ->isSpecificBuiltinType(clang::BuiltinType::LongDouble);
      });

  // The left operand of a shift or a subscript is evaluated first.
  if (auto *op = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
      op && arg_begin == 0 && info.args.size() == 2 &&
      (op->getOperator() == clang::OO_LessLess ||
       op->getOperator() == clang::OO_GreaterGreater ||
       op->getOperator() == clang::OO_Subscript) &&
      info.args[0].kind == Kind::Hoisted &&
      info.args[1].kind == Kind::Materialized &&
      MayHaveSideEffects(ctx_, info.args[0].expr)) {
    return info;
  }

  // Inline arguments that don't alias
  clang::Expr *receiver = GetCallObject(expr);
  auto *operator_call = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
  for (auto &ca : info.args) {
    if (ca.kind != Kind::Hoisted) {
      continue;
    }
    bool aliases =
        receiver && (ArgsMayConflict(ca.expr, receiver) ||
                     // The right operand of an assignment is evaluated first.
                     (operator_call && operator_call->isAssignmentOp() &&
                      MayHaveSideEffects(ctx_, receiver) &&
                      MayHaveSideEffects(ctx_, ca.expr)));
    for (const auto &other : info.args) {
      if (&other != &ca && ArgsMayConflict(ca.expr, other.expr)) {
        aliases = true;
        break;
      }
    }
    // Arguments are evaluated in order, as Clang does, which the language
    // requires for the object of a pointer to a member.
    bool first = MayHaveSideEffects(ctx_, ca.expr) &&
                 llvm::any_of(info.args, [&](const CallArg &other) {
                   return &other > &ca && other.kind == Kind::Materialized &&
                          MayHaveSideEffects(ctx_, other.expr);
                 });
    if (!aliases && !first) {
      ca.kind = Kind::Inline;
    }
  }

  return info;
}

void Converter::ConvertParamTy(clang::QualType param_type, clang::Expr *expr) {
  {
    PushExprKind push(*this, ExprKind::AddrOf, param_type->isReferenceType());
    ConvertVarInit(param_type, expr);
  }
  ConvertParamTyConstCast(param_type, expr);
}

void Converter::ConvertFunctionPointerTransmute(clang::Expr *expr,
                                                clang::QualType type) {
  // The integers of pointers are usize, which others are cast from and to.
  bool from_integer = expr->getType()->isIntegralOrEnumerationType();
  bool to_integer = type->isIntegralOrEnumerationType();
  PushParen paren(*this, to_integer);
  StrCat("std::mem::transmute::<");
  if (from_integer) {
    StrCat("usize");
  } else {
    Convert(expr->getType());
  }
  StrCat(',');
  if (to_integer) {
    StrCat("usize");
  } else {
    Convert(type);
  }
  StrCat(">(");
  Convert(expr);
  if (from_integer) {
    StrCat(keyword::kAs, "usize");
  }
  StrCat(')');
  if (to_integer) {
    ConvertCast(type);
  }
}

void Converter::ConvertParamTyConstCast(clang::QualType param_type,
                                        clang::Expr *expr) {
  if (!param_type->isPointerType() || !expr->getType()->isPointerType() ||
      IsVaListType(param_type) || IsVaListType(expr->getType())) {
    return;
  }
  if (auto *suffix = GetConstCastSuffix(param_type->getPointeeType(),
                                        expr->getType()->getPointeeType())) {
    StrCat(suffix);
  }
}

const char *Converter::GetFnPtrCallSuffix(const clang::Expr *callee) const {
  return IsMemberFunctionCallee(callee) ? ".call" : ".unwrap()";
}

bool Converter::EvaluatesCalleeFirst(CallInfo &info) {
  if (!info.is_fn_ptr_call) {
    return false;
  }
  auto *callee = GetCallee(info.expr);
  bool may_have_side_effects = MayHaveSideEffects(ctx_, callee);
  bool may_change =
      llvm::any_of(info.expr->arguments(), [&](const clang::Expr *arg) {
        return MayChangePlace(arg, callee);
      });
  if (AsLambdaClass(callee->getType()) ||
      (!may_have_side_effects && !may_change)) {
    return false;
  }
  // The object of a pointer to a member comes before it.
  if (IsMemberFunctionCallee(callee) && may_have_side_effects &&
      info.args[0].kind == CallArg::Kind::Inline &&
      MayHaveSideEffects(ctx_, info.args[0].expr)) {
    info.args[0].kind = CallArg::Kind::Hoisted;
  }
  // The arguments can't change a pointer that is borrowed for the call.
  return HoistsArgs(info) || (may_change && !EmitsReprCForRecords());
}

void Converter::EmitHoistedArgs(CallInfo &info, clang::Expr *callee) {
  using Kind = CallArg::Kind;
  size_t callee_index = callee && IsMemberFunctionCallee(callee) ? 1 : 0;
  auto emit_callee = [&](size_t index) {
    if (callee && index == callee_index) {
      StrCat(std::format("let __callee = {};", ConvertFreshRValue(callee)));
    }
  };
  for (size_t i = 0; i < info.args.size(); ++i) {
    emit_callee(i);
    auto &ca = info.args[i];
    switch (ca.kind) {
    case Kind::Hoisted:
      StrCat(
          std::format("let {}: {} =", ca.param_name, ToString(ca.param_type)));
      ConvertParamTy(ca.param_type, ca.expr);
      StrCat(';');
      break;
    case Kind::Materialized: {
      auto temporary = CreateTemporary(ca.expr, ca.param_type);
      StrCat(temporary.binding);
      ca.param_name = std::move(temporary.name);
      ca.ref_temp_name = std::move(temporary.ref);
      break;
    }
    case Kind::Inline:
      break;
    }
  }
  if (callee_index == info.args.size()) {
    emit_callee(callee_index);
  }
}

std::string Converter::ConvertArg(const clang::Expr *call,
                                  llvm::function_ref<void()> convert) {
  bool outer_borrows = std::exchange(borrows_, false);
  std::string arg;
  {
    Buffer buf(*this);
    convert();
    arg = std::move(buf).str();
  }
  if (borrows_ && MayHaveSideEffects(ctx_, call)) {
    borrows_ = outer_borrows;
    return std::format("{{ {} }}", MakeFresh(std::move(arg)));
  }
  borrows_ |= outer_borrows;
  return arg;
}

void Converter::EmitArgList(const CallInfo &info) {
  using Kind = CallArg::Kind;
  PushParen call_args(*this);

  auto *method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(
      info.expr->getDirectCallee());
  if (!ufcs_receiver_.empty()) {
    auto receiver = std::exchange(ufcs_receiver_, std::string());
    if (method && TakesReferenceReceiver(method)) {
      receiver = std::format(
          "{}::bind({})",
          GetReferenceMarker(method->getRefQualifier() == clang::RQ_RValue),
          receiver);
    }
    StrCat(receiver, token::kComma);
  }

  // A member function takes the object before the storage of its result.
  std::optional<unsigned> slot_index;
  if (IsReturnSlotCall(info.expr)) {
    assert(in_place_.expr == info.expr);
    slot_index = IsMemberFunctionCallee(info.expr->getCallee()) ? 1 : 0;
  }

  for (unsigned i = 0; i <= info.args.size(); i++) {
    if (i == slot_index) {
      StrCat(in_place_.receiver, token::kComma);
    }
    if (i == info.args.size()) {
      break;
    }
    const auto &ca = info.args[i];
    bool bind = IsReferenceToObject(ca.param_type);
    if (bind) {
      StrCat(GetReferenceMarker(ca.param_type->isRValueReferenceType()),
             "::bind");
    }
    {
      PushParen bind_paren(*this, bind);
      switch (ca.kind) {
      case Kind::Hoisted:
        StrCat(ca.param_name);
        break;
      case Kind::Materialized:
        if (UsesReturnSlot(ca.param_type)) {
          StrCat(std::format("{}::bind({})", GetParameterObjectMarker(),
                             ca.ref_temp_name));
        } else {
          StrCat(ca.ref_temp_name);
        }
        break;
      case Kind::Inline: {
        StrCat(ConvertArg(info.expr,
                          [&] { ConvertParamTy(ca.param_type, ca.expr); }));

        if (info.is_libc_passthrough) {
          StrCat(
              std::format("as {}", Mapper::GetParamType(*this, info.expr, i)));
        }
        break;
      }
      }
    }

    StrCat(token::kComma);
  }

  if (info.is_variadic) {
    bool as_list = info.has_list_of_variadic_args || info.passes_long_double;
    if (info.has_list_of_variadic_args) {
      StrCat("Box::new");
    }
    {
      PushParen box(*this, info.has_list_of_variadic_args);
      PushBracket push(*this, as_list);
      EmitVariadicArgs(info.variadic_args, as_list);
    }
    if (info.passes_long_double) {
      StrCat(".as_ptr()");
    }
  }
}

void Converter::EmitVariadicArgs(llvm::ArrayRef<clang::Expr *> args,
                                 bool into_va_arg) {
  for (auto *arg : args) {
    {
      PushParen p(*this);
      ConvertVariadicArg(arg);
    }
    if (into_va_arg) {
      StrCat(".into()");
    }
    StrCat(token::kComma);
  }
}

void Converter::HoistReceiver(const CallInfo &info) {
  auto *object = GetCallObject(info.expr);
  if (ufcs_receiver_.empty() || !HoistsArgs(info) || !object ||
      (!MayHaveSideEffects(ctx_, object) &&
       llvm::none_of(info.expr->arguments(), [&](const clang::Expr *arg) {
         return arg != object && MayChangePlace(arg, object);
       }))) {
    return;
  }
  StrCat(std::format("let __object = {};", ufcs_receiver_));
  ufcs_receiver_ = "__object";
}

void Converter::EmitCall(CallInfo &&info) {
  std::string method;
  if (clang::isa<clang::CXXMemberCallExpr>(info.expr) && !info.is_fn_ptr_call) {
    Buffer buf(*this);
    PushExprKind push(*this, ExprKind::Callee);
    Convert(GetCallee(info.expr));
    method = std::move(buf).str();
  }
  HoistReceiver(info);
  auto receiver = std::exchange(ufcs_receiver_, std::string());
  auto *first_callee =
      EvaluatesCalleeFirst(info) ? GetCallee(info.expr) : nullptr;
  EmitHoistedArgs(info, first_callee);
  ufcs_receiver_ = std::move(receiver);

  if (!method.empty()) {
    StrCat(method);
  } else if (first_callee) {
    StrCat("__callee", GetFnPtrCallSuffix(first_callee));
  } else if (info.is_fn_ptr_call) {
    EmitFnPtrCall(info.expr);
  } else if (info.is_libc_passthrough) {
    auto *direct_callee = info.expr->getDirectCallee();
    assert(direct_callee);
    // The crate libc does not declare these.
    static constexpr llvm::StringLiteral kDeclaredHere[] = {
        "asprintf", "dprintf", "fwprintf", "swprintf", "wprintf"};
    auto name = direct_callee->getName();
    if (info.passes_long_double) {
      StrCat(std::format("libcc2rs::unsafe_va::v{}", name.str()));
    } else {
      StrCat(llvm::is_contained(kDeclaredHere, name) ? "libcc2rs::c_api::"
                                                     : "libc::",
             name);
    }
  } else {
    PushExprKind push(*this, ExprKind::Callee);
    Convert(GetCallee(info.expr));
  }

  EmitArgList(info);
}

// A lambda with an explicit object parameter is both called and an argument.
bool Converter::ConvertCallOfOwnArgument(clang::CallExpr *expr) {
  auto *op_call = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
  auto *method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(
      op_call ? op_call->getDirectCallee() : nullptr);
  if (!method || !method->isExplicitObjectMemberFunction() ||
      !method->getParent()->isLambda()) {
    return false;
  }
  auto *object = op_call->getArg(0);
  auto type = object->getType().getUnqualifiedType();
  auto *record = type->getAsCXXRecordDecl();
  auto *source = object->IgnoreImplicit();
  if (auto *copy = clang::dyn_cast<clang::CXXConstructExpr>(source);
      copy && copy->getConstructor()->isCopyOrMoveConstructor()) {
    source = copy->getArg(0)->IgnoreImplicit();
  }
  if (!record ||
      GetCallee(expr)->IgnoreParenCasts() != object->IgnoreParenCasts() ||
      clang::isa<clang::DeclRefExpr, clang::MemberExpr>(
          source->IgnoreParenCasts())) {
    return false;
  }
  bool by_value = object->isPRValue();
  auto *copy =
      by_value
          ? sema_->LookupCopyingConstructor(record, clang::Qualifiers::Const)
          : nullptr;
  if (by_value && !copy) {
    return false;
  }
  ConvertInFullExpression([&] {
    PushParen outer(*this);
    PushBrace block(*this);
    auto *bound = BindObject(object);
    if (copy) {
      bound = MakeConstructExpr(ctx_, type, copy, bound);
    }
    op_call->setArg(0, bound);
    ConvertGenericCallExpr(op_call);
    op_call->setArg(0, object);
  });
  return true;
}

void Converter::ConvertGenericCallExpr(clang::CallExpr *expr) {
  if (ConvertCallOfOwnArgument(expr)) {
    return;
  }
  auto info = CollectCallInfo(expr);
  // The refcount model ends the borrows of the arguments with the call.
  bool block = !*keyword_unsafe_ || HoistsArgs(info);
  ScopedValue outlive(temporaries_outlive_block_,
                      temporaries_outlive_block_ ||
                          (block && MayReferToObject(expr)));
  PushParen outer(*this, block);
  PushBrace brace(*this, block);
  EmitCall(std::move(info));
}

bool Converter::HoistsArgs(const CallInfo &info) {
  return llvm::any_of(info.args, [](const CallArg &arg) {
    return arg.kind != CallArg::Kind::Inline;
  });
}

std::string Converter::GetUFCSName(const clang::CXXMethodDecl *method) const {
  if (auto *trait = GetRecordTrait(method)) {
    return std::format("<{} as {}>", GetRecordName(method->getParent()),
                       trait->name);
  }
  return GetRecordSpelling(method->getParent());
}

const RecordTraitSpelling &
Converter::GetRecordTraitSpelling(const RecordTrait &trait) const {
  return trait.unsafe;
}

void Converter::ConvertUserOperatorCall(clang::CXXOperatorCallExpr *expr) {
  auto *callee = expr->getDirectCallee();
  auto info = CollectCallInfo(expr);
  // A call needs a block only if it binds its arguments first, or, in the
  // refcount model, to end the borrows of its arguments with it.
  bool block = HoistsArgs(info) || (!isVoid() && !*keyword_unsafe_);
  PushParen outer(*this, block);
  PushBrace brace(*this, block);
  auto *method = clang::dyn_cast<clang::CXXMethodDecl>(callee);
  std::string receiver;
  if (method && method->isImplicitObjectMemberFunction()) {
    SetUFCSReceiver(expr->getArg(0), false, method);
    // The right operand of an assignment is evaluated first.
    if (!expr->isAssignmentOp()) {
      HoistReceiver(info);
    }
    receiver = std::exchange(ufcs_receiver_, std::string());
  }
  EmitHoistedArgs(info);
  ufcs_receiver_ = std::move(receiver);
  if (method) {
    StrCat(GetUFCSName(method), token::kDoubleColon,
           GetCalledMethodName(method, nullptr));
  } else {
    StrCat(GetNamedDeclAsString(callee->getCanonicalDecl()));
  }
  EmitArgList(info);
}

void Converter::ConvertAssignCall(clang::CallExpr *expr,
                                  const clang::CXXMethodDecl *method) {
  using Kind = CallArg::Kind;
  auto info = CollectCallInfo(expr);
  // The assign macro is an expression, in a block only if it binds its
  // arguments first.
  bool block = HoistsArgs(info);
  PushParen outer(*this, block);
  PushBrace brace(*this, block);
  EmitHoistedArgs(info);
  // The objects are written as in C++: a bound reference is dereferenced,
  // and a source that is not an object of the class is reached from the
  // pointer to it.
  const auto &arg = info.args[0];
  std::string src;
  if (arg.kind == Kind::Hoisted) {
    src = std::format("*{}", arg.param_name);
  } else if (arg.kind == Kind::Materialized) {
    src = arg.param_name;
  } else if (auto *object = const_cast<clang::Expr *>(
                                IgnoreTransparentStdCall(ctx_, arg.expr))
                                ->IgnoreParenNoopCasts(ctx_);
             object->isGLValue() && !IsTemporaryObject(ctx_, object) &&
             object->getType()->getAsCXXRecordDecl() == method->getParent()) {
    src = ConvertObjectOperand(object);
  } else {
    src = std::format("*{}", ConvertArg(expr, [&] {
                        ConvertParamTy(arg.param_type, arg.expr);
                      }));
  }
  if (GetRecordTrait(method) == &kMoveAssignable) {
    src = std::format("{}({})", GetReferenceMarker(true), src);
  }
  std::string dst;
  if (auto *member = clang::dyn_cast<clang::CXXMemberCallExpr>(expr)) {
    auto *callee = clang::cast<clang::MemberExpr>(member->getCallee());
    dst = ConvertObjectOperand(callee->getBase(), callee->isArrow());
  } else {
    dst = ConvertObjectOperand(expr->getArg(0));
  }
  StrCat(std::format("assign!({} = {})", dst, src));
}

std::optional<Converter::TempMaterializationCtx>
Converter::ConvertCallExpr(clang::CallExpr *expr) {
  auto *callee = expr->getCallee();

  if (IsBuiltinConstantP(callee)) {
    clang::APValue V;
    StrCat(expr->getArg(0)->isCXX11ConstantExpr(ctx_
#if CLANG_VERSION_MAJOR >= 24
                                                ,
                                                V
#endif
                                                )
               ? token::kOne
               : token::kZero);
  } else if (Mapper::Contains(ctx_, expr) &&
             !RuleRegistry::IsLibcPassthrough(ctx_, expr)) {
    auto **args = expr->getArgs();
    auto num_args = expr->getNumArgs();
    auto ctx = CollectRefBindingTempArgs(expr);
    StrCat(GetMappedAsString(expr, args, num_args, &ctx));
    return ctx;
  } else if (auto *method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(
                 expr->getDirectCallee());
             method && (GetRecordTrait(method) == &kCopyAssignable ||
                        GetRecordTrait(method) == &kMoveAssignable)) {
    ConvertAssignCall(expr, method);
  } else if (auto *opcall = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
             opcall && !AsLambdaOperatorCall(opcall->getDirectCallee())) {
    // Calls to other operators are converted by VisitCallExpr.
    assert(IsUserOperatorCall(opcall));
    ConvertUserOperatorCall(opcall);
  } else {
    ConvertGenericCallExpr(expr);
  }
  return std::nullopt;
}

static std::string getTypedLiteral(const char *num, std::string_view type) {
  if (type.contains("::")) {
    // Not a builtin type
    return std::format("({} as {})", num, type);
  }
  return std::format("{}_{}", num, type);
}

std::string Converter::getIntegerLiteral(clang::IntegerLiteral *expr,
                                         bool incl_type,
                                         const clang::QualType *type) {
  auto value = GetIntegerLiteralValue(ctx_, expr, type, CharRustTypeIsSigned());
  llvm::SmallString<16> num_as_string;
  value.toString(num_as_string, 10);
  if (num_as_string[0] != '-' && !incl_type) {
    if (type && (*type)->isFloatingType() &&
        num_as_string.find('.') == llvm::StringRef::npos) {
      num_as_string += ".0";
    }
    return std::string(num_as_string);
  }

  auto ty = type ? *type : expr->getType();
  if (auto *enum_type = ty->getAs<clang::EnumType>()) {
    ty = enum_type->getDecl()->getIntegerType();
  }
  auto type_as_string = GetUnsafeTypeAsString(ty);

  if (ty->isFloatingType() || incl_type) {
    return getTypedLiteral(num_as_string.c_str(), type_as_string);
  }

  return static_cast<std::string>(num_as_string);
}

bool Converter::VisitIntegerLiteral(clang::IntegerLiteral *expr) {
  if (auto str = GetMappedAsString(expr); !str.empty()) {
    EmitFresh(str);
    return false;
  }
  EmitFresh(
      getIntegerLiteral(expr, Mapper::Map(*this, expr->getType()) != "i32"));
  return false;
}

bool Converter::VisitImaginaryLiteral(clang::ImaginaryLiteral *expr) {
  EmitFresh(std::format("::libcc2rs::Complex::new(0 as {}, {})",
                        GetUnsafeTypeAsString(expr->getSubExpr()->getType()),
                        ConvertFreshRValue(expr->getSubExpr())));
  return false;
}

bool Converter::VisitFloatingLiteral(clang::FloatingLiteral *expr) {
  EmitFresh(GetNumAsString(expr->getValue()));
  return false;
}

bool Converter::VisitCharacterLiteral(clang::CharacterLiteral *expr) {
  std::string ch;
  if (expr->getKind() != clang::CharacterLiteralKind::Ascii) {
    ch = std::to_string(expr->getValue());
  } else {
    auto uc = static_cast<unsigned char>(expr->getValue());
    ch = (uc > 0x7F ? "b'" : "'") + GetEscapedCharLiteral(expr->getValue()) +
         '\'';
  }
  {
    PushParen paren(*this);
    StrCat(ch, keyword::kAs, ToStringBase(expr->getType()));
  }
  MarkFresh();
  return false;
}

std::string Converter::GetEscapedStringLiteral(clang::Expr *expr,
                                               uint64_t pad_nulls,
                                               size_t max_size) const {
  auto str_expr = clang::dyn_cast<clang::StringLiteral>(expr->IgnoreCasts());
  assert(str_expr);
  auto raw = str_expr->getString();
  std::string out;
  out.push_back('"');
  for (unsigned char c : raw.take_front(max_size)) {
    out += GetEscapedCharLiteral(static_cast<char>(c));
  }
  for (uint64_t i = 0; i < pad_nulls; ++i) {
    out += "\\0";
  }
  out.push_back('"');
  return out;
}

bool Converter::IsArrayInitContext() const {
  return !curr_init_type_.empty() && curr_init_type_.back()->isArrayType();
}

std::string
Converter::GetCodeUnitArrayLiteral(const clang::StringLiteral *expr) {
  auto elem_type =
      ToStringBase(ctx_.getAsArrayType(expr->getType())->getElementType());
  uint64_t len = expr->getLength();
  uint64_t total = len + 1;
  if (IsArrayInitContext()) {
    if (auto *arr_ty = ctx_.getAsConstantArrayType(curr_init_type_.back())) {
      total = std::max(arr_ty->getSize().getZExtValue(), len);
    }
  }
  std::string out = "[";
  for (uint64_t i = 0; i < total; ++i) {
    out += std::format("{} as {}, ", i < len ? expr->getCodeUnit(i) : 0,
                       elem_type);
  }
  out += ']';
  return out;
}

// The location of a default argument or initializer is that of the outermost
// expression that uses it.
void Converter::EnterDefaultExpr(const clang::Expr *expr) {
  auto *user = default_exprs_.lookup(expr);
  if (!user) {
    user = expr;
  }
  auto enter = [&](auto &self, const clang::Stmt *stmt) -> void {
    if (!stmt) {
      return;
    }
    if (auto *arg = clang::dyn_cast<clang::CXXDefaultArgExpr>(stmt)) {
      default_exprs_[arg] = user;
      self(self, arg->getExpr());
    } else if (auto *init = clang::dyn_cast<clang::CXXDefaultInitExpr>(stmt)) {
      default_exprs_[init] = user;
      self(self, init->getExpr());
    } else if (auto *location = clang::dyn_cast<clang::SourceLocExpr>(stmt)) {
      default_exprs_[location] = user;
    }
    for (auto *child : stmt->children()) {
      self(self, child);
    }
  };
  auto *arg = clang::dyn_cast<clang::CXXDefaultArgExpr>(expr);
  enter(enter, arg ? arg->getExpr()
                   : clang::cast<clang::CXXDefaultInitExpr>(expr)->getExpr());
}

// The value of a source location, as an expression with literals.
clang::Expr *Converter::GetSourceLocationLiteral(const clang::APValue &value,
                                                 clang::QualType type,
                                                 clang::SourceLocation loc,
                                                 bool is_file) {
  if (value.isInt()) {
    return clang::IntegerLiteral::Create(ctx_, value.getInt(), type, loc);
  }
  if (value.isStruct()) {
    llvm::SmallVector<clang::Expr *> fields;
    for (auto *field : type->getAsRecordDecl()->fields()) {
      fields.push_back(GetSourceLocationLiteral(
          value.getStructField(field->getFieldIndex()), field->getType(), loc,
          field->getName() == "_M_file_name"));
    }
    auto *list = new (ctx_)
        clang::InitListExpr(ctx_, loc, fields, loc, /*isExplicit=*/true);
    list->setType(type);
    return list;
  }
  auto base = value.getLValueBase();
  if (auto *decl = base.dyn_cast<const clang::ValueDecl *>()) {
    auto *object = clang::cast<clang::UnnamedGlobalConstantDecl>(decl);
    auto *literal = GetSourceLocationLiteral(
        object->getValue(), object->getType().getUnqualifiedType(), loc,
        /*is_file=*/false);
    return clang::UnaryOperator::Create(
        ctx_,
        new (ctx_) clang::MaterializeTemporaryExpr(
            object->getType(), literal, /*BoundToLvalueReference=*/true),
        clang::UO_AddrOf, type, clang::VK_PRValue, clang::OK_Ordinary, loc,
        /*CanOverflow=*/false, clang::FPOptionsOverride());
  }
  auto text = clang::cast<clang::StringLiteral>(base.get<const clang::Expr *>())
                  ->getString();
  // The name of a file is that of __FILE__, which doesn't have its directory.
  if (is_file) {
    text = llvm::sys::path::filename(text);
  }
  return clang::ImplicitCastExpr::Create(
      ctx_, type, clang::CK_ArrayToPointerDecay,
      ctx_.getPredefinedStringLiteralFromCache(text), nullptr,
      clang::VK_PRValue, clang::FPOptionsOverride());
}

bool Converter::VisitSourceLocExpr(clang::SourceLocExpr *expr) {
  auto value = expr->EvaluateInContext(ctx_, default_exprs_.lookup(expr));
  Convert(GetSourceLocationLiteral(
      value, expr->getType(), expr->getLocation(),
      expr->getIdentKind() == clang::SourceLocIdentKind::File ||
          expr->getIdentKind() == clang::SourceLocIdentKind::FileName));
  return false;
}

std::string Converter::GetCharArrayLiteral(const clang::StringLiteral *expr) {
  std::string out = "(&[";
  for (char c : expr->getString()) {
    auto value = CharRustTypeIsSigned()
                     ? std::to_string(static_cast<signed char>(c))
                     : std::to_string(static_cast<unsigned char>(c));
    out += getTypedLiteral(value.c_str(), CharRustType()) + ", ";
  }
  out += getTypedLiteral("0", CharRustType()) + "])";
  return out;
}

bool Converter::VisitStringLiteral(clang::StringLiteral *expr) {
  if (IsCodeUnitStringLiteral(expr)) {
    auto literal = GetCodeUnitArrayLiteral(expr);
    // A pointer to the array.
    if (isAddrOf()) {
      literal = std::format("&{} as *const {}", literal,
                            GetUnsafeTypeAsString(expr->getType()));
    }
    EmitFresh(literal);
    return false;
  }

  auto init_type = curr_init_type_.empty()
                       ? clang::QualType()
                       : curr_init_type_.back().getNonReferenceType();
  if (!init_type.isNull() && init_type->isArrayType()) {
    if (auto *arr_ty = ctx_.getAsConstantArrayType(init_type)) {
      uint64_t arr_size = arr_ty->getSize().getZExtValue();
      if (expr->getString().empty()) {
        StrCat(std::format("[0 as libc::c_char; {}]", arr_size));
        MarkFresh();
        return false;
      }
      uint64_t pad = arr_size > expr->getString().size()
                         ? arr_size - expr->getString().size()
                         : 0;
      EmitFresh(std::format("std::mem::transmute(*b{})",
                            // C drops what the array has no room for.
                            GetEscapedStringLiteral(expr, pad, arr_size)));
      return false;
    }
    EmitFresh(std::format("std::mem::transmute(*b{})",
                          GetEscapedStringLiteral(expr, 1)));
    return false;
  }
  std::string literal;
  if (expr->getString().contains('\0')) {
    literal = GetCharArrayLiteral(expr);
  } else {
    literal = std::format("c{}", GetEscapedStringLiteral(expr, 0));
  }
  // A pointer to the array.
  if (isAddrOf()) {
    literal = std::format("{}.as_ptr().cast::<{}>()", literal,
                          ToString(expr->getType()));
  }
  EmitFresh(literal);
  return false;
}

bool Converter::VisitCXXBoolLiteralExpr(clang::CXXBoolLiteralExpr *expr) {
  EmitBoolLiteral(expr->getValue());
  return false;
}

void Converter::EmitBoolLiteral(bool value) {
  EmitFresh(value ? keyword::kTrue : keyword::kFalse);
}

bool Converter::VisitCXXNoexceptExpr(clang::CXXNoexceptExpr *expr) {
  EmitBoolLiteral(expr->getValue());
  return false;
}

std::string Converter::GetForeignEnumerator(const clang::EnumConstantDecl *decl,
                                            clang::QualType type) {
  return std::format("({}_{})", llvm::toString(decl->getInitVal(), 10),
                     GetUnboxedTypeAsString(type));
}

void Converter::ConvertIntegerToEnumeralCast(clang::Expr *to,
                                             clang::Expr *from) {
  // Short circuit `(X as i32) as Enum` to `X`
  if (auto ref =
          clang::dyn_cast<clang::DeclRefExpr>(from->IgnoreParenImpCasts())) {
    if (auto ec = clang::dyn_cast<clang::EnumConstantDecl>(ref->getDecl())) {
      auto src_enum = clang::dyn_cast<clang::EnumDecl>(ec->getDeclContext());
      auto dst_enum = to->getType()->getAs<clang::EnumType>();
      if (src_enum && dst_enum && dst_enum->getDecl() == src_enum) {
        EmitFresh(IsForeignEnum(src_enum)
                      ? GetForeignEnumerator(ec, src_enum->getIntegerType())
                      : EnumeratorName(ec));
        return;
      }
    }
  }
  if (auto *type = to->getType()->getAsCanonical<clang::EnumType>();
      type && IsForeignEnum(type->getDecl())) {
    StrCat(std::format("({} as {})", ConvertRValue(from),
                       ToString(type->getDecl()->getIntegerType())));
    MarkFresh();
    return;
  }
  PushParen paren(*this);
  {
    PushParen inner(*this);
    Convert(from);
  }
  StrCat(keyword::kAs, GetUnsafeTypeAsString(to->getType()));
  MarkFresh();
}

void Converter::ConvertIntegralToBooleanCast(clang::ImplicitCastExpr *expr) {
  auto sub_expr = expr->getSubExpr();
  auto *stripped = sub_expr->IgnoreParenImpCasts();

  if (auto *enum_type = sub_expr->getType()->getAs<clang::EnumType>();
      enum_type && enum_type->getDecl()->getIntegerType()->isBooleanType()) {
    Convert(sub_expr);
    return;
  }

  if (auto binop = clang::dyn_cast<clang::BinaryOperator>(stripped);
      binop && (binop->isComparisonOp() || binop->isLogicalOp())) {
    // Comparisons and logical ops produce a bool, which C makes an int.
    PushParen paren(*this);
    ConvertBinaryOperator(binop);
    return;
  }
  if (auto *unop = clang::dyn_cast<clang::UnaryOperator>(stripped);
      unop && unop->getOpcode() == clang::UO_LNot) {
    Convert(NormalizeToBool(unop, ctx_));
    return;
  }
  if (auto *literal = clang::dyn_cast<clang::IntegerLiteral>(stripped)) {
    EmitFresh(literal->getValue().isZero() ? keyword::kFalse : keyword::kTrue);
    return;
  }

  PushParen paren(*this);
  Convert(sub_expr);
  StrCat(token::kDiff);
  EmitFresh(sub_expr->getType()->isFloatingType() ? "0.0" : "0");
}

bool Converter::IsCastRedundantInRust(clang::Expr *expr,
                                      clang::QualType target_type) {
  auto target = GetUnsafeTypeAsString(target_type);
  if (const auto *rule = RuleRegistry::GetExprRule(ctx_, expr)) {
    return rule->return_type.type == target;
  }
  return GetUnsafeTypeAsString(expr->getType()) == target;
}

bool Converter::VisitCXXBindTemporaryExpr(clang::CXXBindTemporaryExpr *expr) {
  if (ForwardsStorage(expr, expr->getSubExpr())) {
    return true;
  }
  if (isVoid() && full_expression_temporaries_) {
    auto temporary = CreateTemporary(
        expr->getSubExpr(), ctx_.getLValueReferenceType(expr->getType()));
    PushBrace block(*this);
    StrCat(temporary.binding);
    MarkFresh();
    return false;
  }
  return true;
}

bool Converter::VisitCastExpr(clang::CastExpr *expr) {
  bool forwards = expr->getCastKind() == clang::CK_ConstructorConversion ||
                  expr->getCastKind() == clang::CK_UserDefinedConversion ||
                  (expr->getCastKind() == clang::CK_NoOp && expr->isPRValue() &&
                   expr->getSubExpr()->isPRValue());
  if (forwards && ForwardsStorage(expr, expr->getSubExpr())) {
    Convert(expr->getSubExpr());
    return false;
  }
  return !ConvertHierarchyCast(expr);
}

bool Converter::IsDerivedToBase(const clang::CastExpr *expr) {
  return expr->getCastKind() == clang::CK_DerivedToBase ||
         expr->getCastKind() == clang::CK_UncheckedDerivedToBase;
}

clang::Expr *
Converter::BuildBaseAccess(clang::Expr *object, bool is_arrow,
                           clang::QualType type,
                           llvm::ArrayRef<clang::FieldDecl *> path) {
  auto object_type =
      is_arrow ? object->getType()->getPointeeType() : object->getType();
  for (auto *field : path) {
    auto field_type =
        ctx_.getQualifiedType(field->getType(), object_type.getQualifiers());
    if (auto *pointer = GetVirtualBasePointer(field)) {
      auto *base = clang::MemberExpr::CreateImplicit(
          ctx_, object, is_arrow, pointer, pointer->getType(),
          is_arrow ? clang::VK_LValue : object->getValueKind(),
          clang::OK_Ordinary);
      object = clang::UnaryOperator::Create(
          ctx_,
          clang::ImplicitCastExpr::Create(
              ctx_, pointer->getType(), clang::CK_LValueToRValue, base,
              /*BasePath=*/nullptr, clang::VK_PRValue,
              clang::FPOptionsOverride()),
          clang::UO_Deref, field_type, clang::VK_LValue, clang::OK_Ordinary,
          object->getExprLoc(), /*CanOverflow=*/false,
          clang::FPOptionsOverride());
      is_arrow = false;
      object_type = field_type;
      continue;
    }
    object = clang::MemberExpr::CreateImplicit(
        ctx_, object, is_arrow, field, field_type,
        is_arrow ? clang::VK_LValue : object->getValueKind(),
        clang::OK_Ordinary);
    is_arrow = false;
    object_type = field_type;
  }
  // A cast may also add qualifiers.
  object->setType(type);
  return object;
}

void Converter::ResolveBaseObject(clang::MemberExpr *expr) {
  if (!expr->isArrow()) {
    return;
  }
  // The conversion of the object to the qualifiers of a method is a cast too.
  auto *base = expr->getBase()->IgnoreParens();
  while (auto *no_op = clang::dyn_cast<clang::ImplicitCastExpr>(base)) {
    if (no_op->getCastKind() != clang::CK_NoOp) {
      break;
    }
    base = no_op->getSubExpr()->IgnoreParens();
  }
  auto *cast = clang::dyn_cast<clang::CastExpr>(base);
  if (!cast || !IsDerivedToBase(cast)) {
    return;
  }
  auto path = GetBasePath(cast);
  if (path.empty()) {
    return;
  }
  expr->setBase(BuildBaseAccess(cast->getSubExpr(), /*is_arrow=*/true,
                                expr->getBase()->getType()->getPointeeType(),
                                path));
  expr->setArrow(false);
}

bool Converter::ConvertHierarchyCast(clang::CastExpr *expr) {
  bool to_derived = expr->getCastKind() == clang::CK_BaseToDerived;
  if (expr->getCastKind() == clang::CK_Dynamic) {
    ConvertDynamicCast(clang::cast<clang::CXXDynamicCastExpr>(expr));
    return true;
  }
  if (!to_derived && !IsDerivedToBase(expr)) {
    return false;
  }
  auto path = GetBasePath(expr);
  if (path.empty()) {
    return false;
  }
  auto *sub_expr = expr->getSubExpr();
  auto type = expr->getType();
  ScopedValue names_type(names_null_type_, true);
  if (to_derived) {
    if (type->isPointerType()) {
      EmitFresh(ConvertDowncast(ToString(sub_expr), type, path,
                                IsNeverNull(sub_expr)));
      return true;
    }
    auto ptr = ConvertDowncast(ConvertFreshPointer(sub_expr),
                               ctx_.getPointerType(type), path,
                               /*never_null=*/true);
    if (isAddrOf()) {
      EmitFresh(ptr);
    } else {
      EmitPointee(std::move(ptr), type, /*fresh=*/true);
    }
    return true;
  }
  if (!type->isPointerType()) {
    auto *object = sub_expr;
    while (auto *cast =
               clang::dyn_cast<clang::CastExpr>(object->IgnoreParens())) {
      if (cast->getCastKind() != clang::CK_NoOp || !cast->isGLValue()) {
        break;
      }
      object = cast->getSubExpr();
    }
    if (isAddrOf() && EmitsReprCForRecords() && !type.isConstQualified() &&
        object->getType().isConstQualified()) {
      // The base of a const object as one that is mutable.
      EmitFresh(
          std::format("(&raw const {}).cast_mut()",
                      ConvertLValue(BuildBaseAccess(object, /*is_arrow=*/false,
                                                    type.withConst(), path))));
      return true;
    }
    auto *base = BuildBaseAccess(sub_expr, /*is_arrow=*/false, type, path);
    ScopedValue<const clang::Expr *> copied(
        copied_expr_, copied_expr_ == expr ? base : copied_expr_);
    Convert(base);
    return true;
  }
  if (IsNeverNull(sub_expr)) {
    auto *inner = sub_expr->IgnoreParens();
    auto *address = clang::dyn_cast<clang::UnaryOperator>(inner);
    // The base of a const object may be cast to a pointer to a mutable one.
    auto base_type = type->getPointeeType();
    if (inner->getType()->getPointeeType().isConstQualified()) {
      base_type.addConst();
    }
    auto *base = BuildBaseAccess(address ? address->getSubExpr() : inner,
                                 /*is_arrow=*/!address, base_type, path);
    ConvertConstCast(clang::UnaryOperator::Create(
                         ctx_, base, clang::UO_AddrOf,
                         ctx_.getPointerType(base_type), clang::VK_PRValue,
                         clang::OK_Ordinary, expr->getBeginLoc(),
                         /*CanOverflow=*/false, clang::FPOptionsOverride()),
                     GetConstCastSuffix(type->getPointeeType(), base_type));
    return true;
  }
  EmitFresh(ConvertUpcast(ToString(sub_expr), type, path));
  return true;
}

// Whether expr is the address of an object.
bool Converter::IsNeverNull(const clang::Expr *expr) {
  expr = expr->IgnoreParens();
  auto *unary = clang::dyn_cast<clang::UnaryOperator>(expr);
  return clang::isa<clang::CXXThisExpr>(expr) ||
         (unary && unary->getOpcode() == clang::UO_AddrOf);
}

std::string
Converter::GetBaseFieldPath(llvm::ArrayRef<clang::FieldDecl *> path) {
  std::string out;
  for (auto *field : path) {
    out += (out.empty() ? "" : ".") + GetNamedDeclAsString(field);
    if (IsEmptyBase(field)) {
      // The bases of it are at the same address.
      break;
    }
  }
  return out;
}

std::string Converter::ConvertUpcast(std::string ptr, clang::QualType type,
                                     llvm::ArrayRef<clang::FieldDecl *> path) {
  while (!path.empty()) {
    auto direct = path.take_until(GetVirtualBasePointer);
    if (direct.empty()) {
      ptr = std::format(
          "virtual_base_ptr!({}, {})", ptr,
          GetNamedDeclAsString(GetVirtualBasePointer(path.front())));
      path = path.drop_front();
    } else {
      ptr = std::format("base_ptr!({}, {})", ptr, GetBaseFieldPath(direct));
      path = path.drop_front(direct.size());
    }
  }
  return std::format("({} as {})", ptr, ToString(type));
}

std::string Converter::ConvertDowncast(std::string ptr, clang::QualType type,
                                       llvm::ArrayRef<clang::FieldDecl *> path,
                                       bool /*never_null*/) {
  if (GetVirtualBasePointer(path.front())) {
    auto base = path.front()->getType();
    if (path.size() > 1) {
      ptr = ConvertDowncast(ptr, ctx_.getPointerType(base), path.drop_front(),
                            /*never_null=*/true);
    }
    return std::format("(VirtualBase::<{}>::owner({} as *mut _) as {})",
                       ToString(base), ptr, ToString(type));
  }
  return std::format("(derived_ptr!({}, {}, {}) as {})", ptr,
                     GetRecordName(GetRecordOfField(path.front())),
                     GetBaseFieldPath(path), ToString(type));
}

// Whether the expression is a null pointer that is written as 0 or nullptr,
// e.g., (void *)0.
static bool IsConvertedNull(const clang::Expr *expr) {
  auto *cast = clang::dyn_cast<clang::CastExpr>(expr->IgnoreParens());
  while (cast && cast->getCastKind() == clang::CK_NoOp) {
    cast = clang::dyn_cast<clang::CastExpr>(cast->getSubExpr()->IgnoreParens());
  }
  return cast && cast->getCastKind() == clang::CK_NullToPointer;
}

// Whether the element of the array is known to exist.
static bool IsInArrayBounds(const clang::ASTContext &ctx,
                            const clang::ArraySubscriptExpr *expr) {
  auto *array = ctx.getAsConstantArrayType(
      expr->getBase()->IgnoreParenImpCasts()->getType());
  clang::Expr::EvalResult index;
  return array && !expr->getIdx()->isValueDependent() &&
         expr->getIdx()->EvaluateAsInt(index, ctx) &&
         index.Val.getInt().getExtValue() >= 0 &&
         array->getSize().ugt(index.Val.getInt().getZExtValue());
}

// Whether the expression isn't an element that is an array of an array of
// arrays, the row after the last one of which has an address, too.
static bool AreRowsInBounds(const clang::ASTContext &ctx,
                            const clang::Expr *expr) {
  while (auto *row = clang::dyn_cast<clang::ArraySubscriptExpr>(expr)) {
    expr = row->getBase()->IgnoreParenImpCasts();
    if (!expr->getType()->isArrayType()) {
      return true;
    }
    if (!IsInArrayBounds(ctx, row)) {
      return false;
    }
  }
  return true;
}

bool Converter::VisitImplicitCastExpr(clang::ImplicitCastExpr *expr) {
  auto *sub_expr = expr->getSubExpr();
  auto type = expr->getType();
  if (IsComplexCast(expr)) {
    ConvertComplexCast(expr);
    return false;
  }
  if (ConvertBitIntCast(expr) || ConvertVectorCast(expr)) {
    return false;
  }
  switch (expr->getCastKind()) {
  case clang::CastKind::CK_LValueToRValue: {
    PushExprKind push(*this, ExprKind::RValue);
    if (auto value = GetLibraryConstant(ctx_, sub_expr)) {
      EmitConstant(*value, type);
      break;
    }
    // An assignment gives the value that it stores.
    auto *assignment =
        clang::dyn_cast<clang::BinaryOperator>(sub_expr->IgnoreParens());
    if (assignment && assignment->isAssignmentOp() &&
        IsSpecialAccess(assignment->getLHS())) {
      Convert(sub_expr);
      break;
    }
    if (IsSpecialAccess(sub_expr)) {
      EmitFresh(std::format("{}({})",
                            GetAccessFunction("load", sub_expr->getType()),
                            ConvertAtomicPointer(sub_expr, true)));
      break;
    }
    if (!isVoid() && IsVolatileObject(sub_expr)) {
      auto value = ConvertFreshRValue(sub_expr);
      EmitFresh(MayBeAccessedByHandler(sub_expr)
                    ? std::format("::libcc2rs::VolatileAccess::new().get({{ {} "
                                  "}})",
                                  value)
                    : std::format("::std::hint::black_box({})", value));
      break;
    }
    Convert(sub_expr);
    // The value may have been copied out already.
    if (!isFresh()) {
      SetValueFreshness(type);
    }
    break;
  }
  case clang::CastKind::CK_ArrayToPointerDecay: {
    // __va_list_tag [1] decays to __va_list_tag *. Just pass through by value
    if (IsVaListType(sub_expr->getType())) {
      Convert(sub_expr);
      break;
    }
    bool dest_pointee_const = type->getPointeeType().isConstQualified();
    if (IsUnalignedField(sub_expr)) {
      StrCat(ConvertUnalignedPointer(sub_expr, dest_pointee_const));
      StrCat(
          std::format(".cast::<{}>()",
                      ToString(type->getPointeeType().getUnqualifiedType())));
      MarkFresh();
      break;
    }
    if (!AreRowsInBounds(ctx_, sub_expr->IgnoreParens())) {
      PushParen paren(*this);
      auto *row =
          clang::cast<clang::ArraySubscriptExpr>(sub_expr->IgnoreParens());
      ConvertPointerOffset(row->getBase(), row->getIdx());
      ConvertCast(type);
      MarkFresh();
      break;
    }
    {
      PushExprKind push(*this, ExprKind::LValue);
      Convert(sub_expr);
    }
    if (IsStringLiteralExpr(sub_expr)) {
      StrCat(".as_ptr()");
      if (!dest_pointee_const) {
        StrCat(".cast_mut()");
      }
    } else {
      StrCat(dest_pointee_const ? ".as_ptr()" : ".as_mut_ptr()");
    }
    MarkFresh();
    break;
  }
  case clang::CastKind::CK_BitCast: {
    if (IsNullFunctionPointer(expr)) {
      EmitFresh(GetDefaultAsString(type));
      break;
    }
    if (type->isFunctionPointerType() ||
        sub_expr->getType()->isFunctionPointerType()) {
      // A rule's function takes the pointer in the union.
      if (TakesTransparentUnion(sub_expr->getType())) {
        Convert(sub_expr);
        break;
      }
      ConvertFunctionPointerTransmute(sub_expr, type);
      MarkFresh();
      break;
    }
    PushParen paren(*this);
    auto pointer = ToString(sub_expr);
    bool is_reference = llvm::StringRef(pointer).ltrim(" (").starts_with("&") &&
                        !llvm::StringRef(pointer).contains(" as *") &&
                        !llvm::StringRef(pointer).contains("&raw");
    StrCat(pointer);
    if (is_reference) {
      // A reference is cast to a pointer of its type first.
      StrCat(type->getPointeeType().isConstQualified() ? "as *const _"
                                                       : "as *mut _");
    }
    ConvertCast(type);
    MarkFresh();
    break;
  }
  case clang::CastKind::CK_NoOp: {
    if (*keyword_unsafe_ && expr->isGLValue() &&
        type->isIncompleteArrayType()) {
      auto array = ToUnboundedArray(ConvertFreshPointer(sub_expr), type);
      EmitFresh(isAddrOf() ? array : std::format("(*{})", array));
      break;
    }
    if (*keyword_unsafe_ && type->isPointerType() &&
        type->getPointeeType()->isIncompleteArrayType()) {
      EmitFresh(ToUnboundedArray(ConvertFreshRValue(sub_expr),
                                 type->getPointeeType()));
      break;
    }
    if (expr->isGLValue() && isAddrOf() && EmitsReprCForRecords() &&
        type->isPointerType() && sub_expr->getType()->isPointerType()) {
      if (ctx_.hasSameUnqualifiedType(type, sub_expr->getType())) {
        Convert(sub_expr);
        break;
      }
      // A reference to const T * that is bound to a T *.
      PushParen paren(*this);
      Convert(sub_expr);
      ConvertCast(ctx_.getPointerType(type));
      MarkFresh();
      break;
    }
    const char *suffix = nullptr;
    bool type_changed = false;
    if (type->isPointerType() && sub_expr->getType()->isPointerType()) {
      suffix = GetConstCastSuffix(type->getPointeeType(),
                                  sub_expr->getType()->getPointeeType());
      type_changed = !suffix && !IsCastRedundantInRust(sub_expr, type);
      if (suffix && IsConvertedNull(sub_expr)) {
        // The type of a null pointer can't be inferred from that of its copy.
        EmitFresh(GetDefaultAsString(type));
        break;
      }
    }
    if (type_changed) {
      PushParen paren(*this);
      Convert(sub_expr);
      ConvertCast(type);
      MarkFresh();
    } else {
      ConvertConstCast(sub_expr, suffix);
    }
    break;
  }
  case clang::CastKind::CK_FunctionToPointerDecay:
  case clang::CastKind::CK_BuiltinFnToFnPtr: {
    PushExprKind push(*this, ExprKind::AddrOf, !isCallee());
    Convert(sub_expr);
    break;
  }
  case clang::CastKind::CK_DerivedToBase:
  case clang::CastKind::CK_UncheckedDerivedToBase:
    if (auto *record = type->getAsCXXRecordDecl();
        record && record->isEmpty() && !IsUserDefinedDecl(record) &&
        Mapper::Contains(ctx_, type) && !sub_expr->HasSideEffects(ctx_)) {
      // The tags of the library, such as those of the iterator categories, are
      // unrelated in Rust, and have no state.
      EmitFresh(GetUnboxedDefaultAsString(type.getUnqualifiedType()));
      break;
    }
    Convert(sub_expr);
    break;
  case clang::CastKind::CK_ConstructorConversion:
    Convert(sub_expr);
    break;
  case clang::CastKind::CK_IntegralToBoolean:
  case clang::CastKind::CK_FloatingToBoolean:
    ConvertIntegralToBooleanCast(expr);
    break;
  case clang::CastKind::CK_PointerToBoolean:
  case clang::CastKind::CK_MemberPointerToBoolean:
    if (IsNullConstant(sub_expr)) {
      EmitBoolLiteral(false);
      break;
    }
    StrCat(token::kNot);
    ConvertEqualsNullPtr(sub_expr);
    break;
  case clang::CastKind::CK_NullToPointer:
    // The null pointer to a missing symbol (see ResolveSymbols) may be where
    // its type can't be inferred, or in code that isn't reached and
    // dereferences it, which Rust doesn't allow for a literal.
    if (sub_expr->getExprLoc().isValid()) {
      if (*keyword_unsafe_ && names_null_type_ && type->isPointerType() &&
          !type->isFunctionPointerType()) {
        EmitTypedNullPointer(type);
      } else {
        EmitFresh(GetDefaultAsString(type));
      }
    } else if (type->isFunctionPointerType()) {
      EmitFresh(std::format("(None as {})", ToString(type)));
    } else {
      EmitFresh(
          std::format("(::std::ptr::without_provenance_mut::<()>(0) as {})",
                      ToString(type)));
    }
    break;
  case clang::CastKind::CK_NullToMemberPointer:
    EmitFresh(GetUnboxedDefaultAsString(type));
    break;
  case clang::CastKind::CK_BaseToDerivedMemberPointer:
  case clang::CastKind::CK_DerivedToBaseMemberPointer:
    ConvertMemberPtrCast(expr);
    break;
  case clang::CastKind::CK_ReinterpretMemberPointer:
    Convert(sub_expr);
    break;
  case clang::CastKind::CK_UserDefinedConversion:
    // clang doesn't load the function pointer that a conversion function for a
    // call returns a reference to.
    if (expr->isPRValue() && sub_expr->isGLValue() &&
        type->isFunctionPointerType()) {
      StrCat(ConvertFreshRValue(sub_expr));
      break;
    }
    // The call of the conversion function has the type, also as an lvalue.
    if (expr->isGLValue() ||
        ctx_.hasSameUnqualifiedType(type, sub_expr->getType())) {
      Convert(sub_expr);
      break;
    }
    [[fallthrough]];
  default:
    // Before clang 24, a case value is a literal in a ConstantExpr.
    auto *value = sub_expr;
    if (auto *constant = clang::dyn_cast<clang::ConstantExpr>(value)) {
      value = constant->getSubExpr();
    }
    if (auto *literal = clang::dyn_cast<clang::IntegerLiteral>(value)) {
      EmitFresh(getIntegerLiteral(literal, true, &type));
      break;
    }
    // Skip cast if source and target map to the same Rust type.
    if (IsCastRedundantInRust(sub_expr, type)) {
      Convert(sub_expr);
      break;
    }
    if (type->isEnumeralType() && !sub_expr->getType()->isEnumeralType()) {
      ConvertIntegerToEnumeralCast(expr, sub_expr);
      break;
    }
    {
      PushParen outer(*this);
      {
        // as binds tighter than binary operators.
        PushParen inner(*this, clang::isa<clang::BinaryOperator>(sub_expr) ||
                                   Mapper::Contains(ctx_, sub_expr));
        Convert(sub_expr);
      }
      ConvertCast(type, sub_expr->getType());
    }
    MarkFresh();
  }
  return false;
}

// A cast of an integer to a _BitInt with padding.
bool Converter::ConvertBitIntCast(clang::CastExpr *expr) {
  auto *sub_expr = expr->getSubExpr();
  auto type = expr->getType();
  if (expr->getCastKind() != clang::CK_IntegralCast ||
      !IsPaddedBitInt(ctx_, type)) {
    return false;
  }
  auto value = ConvertFreshRValue(sub_expr);
  EmitFresh(TruncateToBitInt(
      type, std::format("({}) as {}", value, GetUnsafeTypeAsString(type))));
  return true;
}

void Converter::ConvertComplexCast(clang::CastExpr *expr) {
  auto *sub_expr = expr->getSubExpr();
  auto to = GetUnsafeTypeAsString(expr->getType().getUnqualifiedType());
  auto from = GetUnsafeTypeAsString(sub_expr->getType().getUnqualifiedType());
  auto value = ConvertFreshRValue(sub_expr);
  EmitFresh(to == from
                ? value
                : std::format("<{} as ::libcc2rs::CastFrom<{}>>::cast_from({})",
                              to, from, value));
}

// The borrow of a place as the pointer to it.
static std::string GetRawBorrow(std::string value) {
  auto borrowed = llvm::StringRef(value).ltrim("( ");
  auto parens = value.substr(0, value.size() - borrowed.size());
  // An array literal isn't a place.
  if (!borrowed.consume_front("&") ||
      (borrowed = borrowed.ltrim()).starts_with("raw ") ||
      borrowed.starts_with("[")) {
    return value;
  }
  bool is_mut = borrowed.consume_front("mut ");
  return std::format("{}&raw {} {}", parens, is_mut ? "mut" : "const",
                     std::string_view(borrowed));
}

void Converter::ConvertConstCast(clang::Expr *expr, const char *suffix) {
  // The pointers of the safe model have the same type.
  if (!EmitsReprCForRecords()) {
    suffix = nullptr;
  }
  {
    PushParen paren(*this, suffix);
    auto value = ToString(expr);
    // The reference that a rule makes of a place has no such method.
    if (suffix) {
      value = GetRawBorrow(std::move(value));
    }
    StrCat(value);
  }
  if (suffix) {
    EmitFresh(suffix);
  }
}

// A cast to a union, an extension of GNU C, initializes the first member of the
// type.
void Converter::ConvertUnionCast(clang::ExplicitCastExpr *expr) {
  auto *sub_expr = expr->getSubExpr();
  auto *list =
      new (ctx_) clang::InitListExpr(ctx_, expr->getBeginLoc(), sub_expr,
                                     expr->getEndLoc(), /*isExplicit=*/true);
  list->setType(expr->getType());
  list->setInitializedFieldInUnion(const_cast<clang::FieldDecl *>(
      clang::CastExpr::getTargetFieldForToUnionCast(
          expr->getType()->getAsRecordDecl(), sub_expr->getType())));
  Convert(list);
}

// The value of a literal, or of one with a minus, that the integer type that it
// is cast to can't hold.
std::optional<std::string>
Converter::GetNarrowedConstant(const clang::Expr *expr, clang::QualType to) {
  const auto *literal = expr->IgnoreParenImpCasts();
  if (auto *op = clang::dyn_cast<clang::UnaryOperator>(literal);
      op && op->getOpcode() == clang::UO_Minus) {
    literal = op->getSubExpr()->IgnoreParens();
  }
  clang::Expr::EvalResult result;
  if (!clang::isa<clang::IntegerLiteral>(literal) || !to->isIntegerType() ||
      to->isBooleanType() || to->isEnumeralType() ||
      !expr->getType()->isIntegerType() || !expr->EvaluateAsInt(result, ctx_)) {
    return std::nullopt;
  }
  const auto &value = result.Val.getInt();
  auto narrowed = value.extOrTrunc(ctx_.getIntWidth(to));
  narrowed.setIsSigned(GetUnsafeTypeAsString(to) == CharRustType()
                           ? CharRustTypeIsSigned()
                           : to->isSignedIntegerType());
  if (llvm::APSInt::isSameValue(value, narrowed)) {
    return std::nullopt;
  }
  return llvm::toString(value, 10);
}

bool Converter::VisitExplicitCastExpr(clang::ExplicitCastExpr *expr) {
  if (auto *bits = clang::dyn_cast<clang::BuiltinBitCastExpr>(expr)) {
    EmitBitCast(bits->getSubExpr(), bits->getType());
    return false;
  }
  auto type = expr->getTypeAsWritten();
  auto *sub_expr = expr->getSubExpr();
  if (expr->getCastKind() == clang::CK_ToUnion) {
    ConvertUnionCast(expr);
    return false;
  }
  if (type->isVoidType()) {
    if (!sub_expr->HasSideEffects(ctx_)) {
      EmitFresh(isVoid() ? "" : "()");
      return false;
    }

    StrCat(token::kRef);
    PushParen paren(*this);
    PushExprKind push(*this, ExprKind::Void);
    Convert(sub_expr);
    return false;
  }
  if (IsComplexCast(expr)) {
    ConvertComplexCast(expr);
    return false;
  }
  if (ConvertBitIntCast(expr) || ConvertVectorCast(expr)) {
    return false;
  }

  if (type->isReferenceType()) {
    auto to = expr->getType();
    auto from = sub_expr->getType();
    bool casts_away_const = sub_expr->isLValue() && !to.isConstQualified() &&
                            from.isConstQualified() &&
                            ctx_.hasSimilarType(to, from);
    // The object is accessed as another type through a pointer to it.
    if (casts_away_const || ReinterpretsObject(ctx_, expr)) {
      auto ptr = ConvertReinterpretedPointer(expr);
      if (isAddrOf() || to->isFunctionType()) {
        EmitFresh(ptr);
      } else {
        EmitPointee(std::move(ptr), to, /*fresh=*/true);
      }
      return false;
    }

    // Any other cast to a reference type only rebinds the operand, it converts
    // nothing
    ConvertConstCast(sub_expr,
                     isAddrOf() ? GetConstCastSuffix(to, from) : nullptr);
    return false;
  }

  if (type->isEnumeralType() && !sub_expr->getType()->isEnumeralType()) {
    ConvertIntegerToEnumeralCast(expr, sub_expr);
    return false;
  }

  switch (expr->getCastKind()) {
  case clang::CastKind::CK_NoOp:
    if (type->isMemberPointerType()) {
      Convert(sub_expr);
      return false;
    }
    break;
  case clang::CastKind::CK_ReinterpretMemberPointer:
    if (expr->getType()->isMemberFunctionPointerType()) {
      EmitFresh(ConvertMemberFunctionPtrCast(expr, {}, /*to_derived=*/true));
      return false;
    }
    Convert(sub_expr);
    return false;
  case clang::CastKind::CK_BaseToDerivedMemberPointer:
  case clang::CastKind::CK_DerivedToBaseMemberPointer:
    ConvertMemberPtrCast(expr);
    return false;
  default:
    break;
  }

  switch (expr->getStmtClass()) {
  case clang::Stmt::CXXConstCastExprClass:
    ConvertConstCast(sub_expr,
                     GetConstCastSuffix(type->getPointeeType(),
                                        sub_expr->getType()->getPointeeType()));
    return false;
  case clang::Stmt::CXXFunctionalCastExprClass:
    if (expr->getCastKind() != clang::CK_PointerToIntegral &&
        expr->getCastKind() != clang::CK_IntegralToPointer &&
        expr->getCastKind() != clang::CK_BitCast) {
      if (sub_expr->getType()->isEnumeralType() && type->isIntegerType()) {
        PushParen paren(*this);
        Convert(sub_expr);
        if (type->isBooleanType()) {
          StrCat(token::kDiff, token::kZero);
        } else {
          ConvertCast(type, sub_expr->getType());
        }
        return false;
      }
      Convert(sub_expr, type);
      return false;
    }
    // T(value) is then the same as (T)value.
    [[fallthrough]];
  case clang::Stmt::CXXReinterpretCastExprClass:
  case clang::Stmt::CXXStaticCastExprClass:
  case clang::Stmt::CStyleCastExprClass:
    if (expr->getType() == sub_expr->getType() ||
        (type->isRecordType() &&
         ctx_.hasSameUnqualifiedType(expr->getType(), sub_expr->getType())) ||
        (expr->getCastKind() == clang::CK_NoOp && type->isRecordType())) {
      return Convert(sub_expr);
    }
    if (type->isFunctionPointerType() ||
        sub_expr->getType()->isFunctionPointerType()) {
      ConvertFunctionPointerTransmute(sub_expr, type);
      return false;
    }
    if (type->isBooleanType() && sub_expr->getType()->isIntegerType() &&
        !sub_expr->getType()->isBooleanType()) {
      PushParen paren(*this);
      Convert(sub_expr);
      StrCat(token::kDiff, token::kZero);
      return false;
    }
    if (auto value = GetNarrowedConstant(sub_expr, type)) {
      // Rust doesn't accept a literal that the type can't hold.
      EmitFresh(std::format(
          "({} as {})",
          getTypedLiteral(value->c_str(),
                          GetUnsafeTypeAsString(sub_expr->getType())),
          GetUnsafeTypeAsString(type)));
      return false;
    }
    {
      PushParen paren(*this);
      {
        PushParen inner(*this, Mapper::Contains(ctx_, sub_expr));
        if (EmitsReprCForRecords() && type->isPointerType() &&
            sub_expr->getType()->isPointerType() &&
            sub_expr->getType()->getPointeeType().isConstQualified() &&
            !type->getPointeeType().isConstQualified()) {
          // No shared reference may be written through.
          StrCat(GetRawBorrow(ToString(sub_expr)));
        } else {
          Convert(sub_expr);
        }
      }
      if (auto *unary_oper = clang::dyn_cast<clang::UnaryOperator>(sub_expr);
          unary_oper && unary_oper->getOpcode() == clang::UO_AddrOf &&
          clang::isa<clang::ArraySubscriptExpr, clang::CXXOperatorCallExpr>(
              unary_oper->getSubExpr())) {
        ConvertCast(sub_expr->getType());
      }
      ConvertCast(type, sub_expr->getType());
    }
    return false;
  default:
    Convert(sub_expr);
    return false;
  }
}

std::string
Converter::ConvertReinterpretedPointer(clang::ExplicitCastExpr *expr) {
  auto *object = expr->getSubExpr();
  auto from = ctx_.getPointerType(object->getType());
  auto to = ctx_.getPointerType(expr->getType());
  if (to->isFunctionPointerType()) {
    return std::format("std::mem::transmute::<{}, {}>({})", ToString(from),
                       ToString(to), ConvertPointer(object));
  }
  ScopedValue no_autoref(autoref_mut_, std::nullopt);
  // The object is not the initializer of a variable, but its address is.
  ScopedPush init_type(curr_init_type_, from);
  auto ptr =
      IsStringLiteralExpr(object)
          ? ConvertPointer(object)
          : std::format("&raw {} {}",
                        object->getType().isConstQualified() ? "const" : "mut",
                        ConvertLValue(object));
  return std::format("({} as {})", ptr, GetUnsafeTypeAsString(to));
}

bool Converter::VisitCXXRewrittenBinaryOperator(
    clang::CXXRewrittenBinaryOperator *expr) {
  if (Mapper::Contains(ctx_, expr)) {
    auto decomposed = expr->getDecomposedForm();
    clang::Expr *args[] = {const_cast<clang::Expr *>(decomposed.LHS),
                           const_cast<clang::Expr *>(decomposed.RHS)};
    StrCat(GetMappedAsString(expr, args, 2, nullptr));
    return false;
  }
  Convert(expr->getSemanticForm());
  return false;
}

// The operand of an operation on constants that Rust finds to fail, which it
// only does in C if it is evaluated.
static clang::Expr *GetFailingOperand(const clang::ASTContext &ctx,
                                      clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto *rhs = expr->getRHS();
  clang::Expr::EvalResult left, right, value;
  if (!lhs->getType()->isIntegerType() || !rhs->getType()->isIntegerType() ||
      rhs->isValueDependent() || lhs->isValueDependent() ||
      !rhs->EvaluateAsInt(right, ctx)) {
    return nullptr;
  }
  const auto &number = right.Val.getInt();
  if (expr->isMultiplicativeOp() && expr->getOpcode() != clang::BO_Mul) {
    return number.isZero() ? rhs : nullptr;
  }
  if (expr->isShiftOp()) {
    return number.isNegative() || number.uge(ctx.getIntWidth(lhs->getType()))
               ? rhs
               : nullptr;
  }
  bool overflows =
      (expr->isAdditiveOp() || expr->getOpcode() == clang::BO_Mul) &&
      expr->getType()->isSignedIntegerType() && lhs->EvaluateAsInt(left, ctx) &&
      !expr->EvaluateAsInt(value, ctx);
  return overflows ? lhs : nullptr;
}

void Converter::HideNullPointer(clang::Expr *pointer) {
  if (*keyword_unsafe_ && pointer->IgnoreParenCasts()->isNullPointerConstant(
                              ctx_, clang::Expr::NPC_ValueDependentIsNotNull)) {
    opaque_ = pointer;
  }
}

bool Converter::VisitBinaryOperator(clang::BinaryOperator *expr) {
  if (auto *operand = GetFailingOperand(ctx_, expr)) {
    opaque_ = operand;
  }
  if (expr->isPtrMemOp()) {
    ConvertMemberPtrAccess(expr);
    return false;
  }

  if (expr->isAssignmentOp() && IsSpecialAccess(expr->getLHS()) &&
      (expr->getLHS()->getType()->isAtomicType() ||
       (!isAddrOf() && !isLValue()))) {
    ConvertAtomicAssignment(expr);
    return false;
  }

  if (ConvertVectorOperator(expr)) {
    return false;
  }

  // In C, the result of an assignment is the pointer that it assigns, rather
  // than the variable, whose address would be taken.
  std::optional<PushExprKind> result;
  if (!EmitsReprCForRecords() && (isAddrOf() || isLValue()) &&
      expr->isAssignmentOp() && !expr->isGLValue()) {
    result.emplace(*this, ExprKind::RValue);
  }

  // The operands have values, even if the result isn't used.
  std::optional<PushExprKind> operands;
  if (isVoid() && !expr->isAssignmentOp() && !expr->isCommaOp() &&
      !expr->isLogicalOp()) {
    operands.emplace(*this, ExprKind::RValue);
  }

  if (expr->isAssignmentOp() && expr->getLHS()->getType()->isArrayType()) {
    // The object of a compound literal.
    auto *ref = clang::cast<clang::DeclRefExpr>(expr->getLHS());
    EmitVarAssignment(clang::cast<clang::VarDecl>(ref->getDecl()),
                      expr->getRHS());
    return false;
  }

  if (expr->isAssignmentOp() && isAddrOf()) {
    ConvertAssignmentRef(expr);
    return false;
  }
  if (expr->isAssignmentOp() && isLValue()) {
    EmitPointee(std::format("({})", ConvertFreshPointer(expr)), expr->getType(),
                /*fresh=*/true);
    return false;
  }

  if (expr->isAssignmentOp()) {
    switch (GetAssignmentOrder(expr)) {
    case AssignmentOrder::Usual:
      break;
    case AssignmentOrder::RhsFirst:
      ConvertAssignmentRhsFirst(
          clang::cast<clang::CompoundAssignOperator>(expr));
      return false;
    case AssignmentOrder::Once:
      ConvertAssignmentOnce(expr);
      return false;
    }
  }

  if (expr->getOpcode() == clang::BO_Cmp) {
    auto *category = ctx_.CompCategories.lookupInfoForType(expr->getType());
    assert(category && "built-in <=> gives a comparison category");
    EmitFresh(std::format(
        "{}::from(std::cmp::{}(&({}), &({})))",
        GetUnboxedTypeAsString(expr->getType()),
        category->isPartial() ? "PartialOrd::partial_cmp" : "Ord::cmp",
        ConvertRValue(expr->getLHS()), ConvertRValue(expr->getRHS())));
    return false;
  }
  bool needs_cast = (expr->isComparisonOp() || expr->isLogicalOp()) &&
                    expr->getType()->isIntegerType() &&
                    !expr->getType()->isBooleanType();
  auto start = rs_code_->size();
  PushParen outer(*this, needs_cast);
  {
    PushParen inner(*this, needs_cast);
    ConvertBinaryOperator(expr);
  }
  if (auto opcode = expr->getOpcode();
      opcode == clang::BO_Add || opcode == clang::BO_Sub ||
      opcode == clang::BO_Mul || opcode == clang::BO_Shl) {
    TruncateBitIntResult(expr, start);
  }
  if (needs_cast) {
    ConvertCast(expr->getType());
  }
  return false;
}

void Converter::ConvertAssignmentRef(clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto *rhs = expr->getRHS();
  auto value = ConvertFreshRValue(rhs);
  std::string ptr;
  {
    PushExprKind push(*this, ExprKind::RValue);
    ptr = ConvertPointerReceiver(
        lhs, GetUnsafeTypeAsString(ctx_.getPointerType(lhs->getType())), {});
  }
  auto left = NewTempName();
  auto right = NewTempName();
  auto assignment =
      std::format("{}.write({})", left, TruncateToBitField(lhs, right));
  if (auto *compound = clang::dyn_cast<clang::CompoundAssignOperator>(expr)) {
    assignment =
        AssignPtrExpr(left, lhs->getType(), [&](std::string_view read) {
          return TruncateToBitField(
              lhs, ConvertCompoundAssignValue(compound, read, right));
        });
  }
  // Evaluate the right operand before finding the place to write. Keep both
  // results in Rust bindings, then return the same place after the write.
  StrCat(
      std::format("match ({{ {0} }}, {1}) {{ ({2}, {3}) => {{ {4}; {3} }} }}",
                  value, ptr, right, left, assignment));
  MarkFresh();
}

Converter::AssignmentOrder
Converter::GetAssignmentOrder(clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto *compound = clang::dyn_cast<clang::CompoundAssignOperator>(expr);
  if (GetPackedBitField(lhs)) {
    return AssignmentOrder::Once;
  }
  if (lhs->getSourceBitField() && !CanBorrowPlace(lhs)) {
    return AssignmentOrder::Once;
  }
  if (compound && IsPaddedBitInt(ctx_, lhs->getType())) {
    return AssignmentOrder::Once;
  }
  if (auto *field = GetTruncatedBitField(lhs);
      field && (compound || !FitsBitField(ctx_, field, expr->getRHS()))) {
    return AssignmentOrder::Once;
  }
  // Translated to `lhs = lhs op rhs`, which reads lhs before rhs.
  bool reads_lhs_first =
      compound && (IsUnsignedArithOp(expr) || lhs->getType()->isPointerType() ||
                   IsComputedInOtherType(compound));

  // The left operand is evaluated again to read it, or for its value after
  // the assignment. Only the latter happens after the object is written, and
  // may then designate another object.
  auto pointed_to = [this](const clang::VarDecl *var) {
    return MayBePointedTo(var);
  };

  bool evaluated_again = reads_lhs_first || !isVoid();
  if ((evaluated_again && MayHaveSideEffects(ctx_, lhs)) ||
      (!isVoid() && WriteMayMovePlace(ctx_, lhs, pointed_to))) {
    return AssignmentOrder::Once;
  }

  if (reads_lhs_first && MayChangePlace(expr->getRHS(), lhs)) {
    return AssignmentOrder::RhsFirst;
  }
  return AssignmentOrder::Usual;
}

void Converter::ConvertAssignmentRhsFirst(clang::CompoundAssignOperator *expr) {
  auto *lhs = expr->getLHS();

  PushBrace brace(*this);
  auto right = NewTempName();
  StrCat(keyword::kLet, right, token::kAssign,
         ConvertFreshRValue(expr->getRHS()), token::kSemiColon);

  // The value of lhs, if used, is read in the same block.
  auto value = ConvertCompoundAssignValue(expr, {}, right);
  {
    PushExprKind push(*this, ExprKind::Void);
    EmitCompoundSetOrAssign(lhs, /*rhs=*/nullptr, value);
  }
  if (!isVoid()) {
    StrCat(token::kSemiColon, ConvertFreshRValue(lhs));
  }
}

void Converter::ConvertAssignmentOnce(clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto *rhs = expr->getRHS();
  auto *compound = clang::dyn_cast<clang::CompoundAssignOperator>(expr);
  auto value = compound ? ConvertFreshRValue(rhs)
                        : ConvertFreshRValue(rhs, lhs->getType());
  auto right = NewTempName();
  EmitUpdateOnce(lhs, value, right, [&](const std::string &object) {
    auto read = ReadUpdated(lhs, object);
    auto body = WriteUpdated(
        lhs, object,
        compound ? ConvertCompoundAssignValue(compound, read, right) : right);
    if (!isVoid() && TypeIsCopyable(lhs->getType())) {
      body += read;
    } else if (!isVoid()) {
      body += std::format("{}.clone()", object);
    }
    return body;
  });
}

void Converter::EmitUpdateOnce(
    clang::Expr *lhs, std::string_view value, std::string_view right,
    llvm::function_ref<std::string(const std::string &)> get_body) {
  bool borrow = CanBorrowPlace(lhs);
  // There are no pointers to bit-fields, but to the objects that have them.
  auto *member = borrow || !lhs->getSourceBitField() ||
                         lhs->getSourceBitField()->getParent()->isUnion()
                     ? nullptr
                     : GetMemberExpr(lhs);
  std::string place;
  if (borrow) {
    ScopedValue storage(converts_bit_storage_,
                        GetPackedBitField(lhs) != nullptr);
    place = std::format("&{}mut ({})", IsUnalignedField(lhs) ? "raw " : "",
                        ConvertLValue(lhs));
  } else {
    // A pointer stored in a place is borrowed, unless the borrows made to find
    // the place may be of the object. A pointer moved out of a block ends them.
    ScopedValue scope(borrows_, false);
    auto ptr = member ? ConvertRecordPtr(member) : ConvertPointer(lhs);
    if (isFresh() || (borrows_ && MayBorrowWrittenObject(lhs))) {
      place = std::format("{{ {} }}", MakeFresh(std::move(ptr)));
    } else {
      place = std::format("&({})", ptr);
    }
  }

  auto left = NewTempName();
  auto body = get_body(
      member ? std::format("(*{}).{}", left,
                           GetNamedDeclAsString(member->getMemberDecl()))
             : std::format("(*{})", left));
  if (borrow) {
    StrCat(std::format("match ({{ {} }}, {}) {{ ({}, {}) => {{ {} }} }}", value,
                       place, right, left, body));
  } else {
    StrCat(std::format(
        "match ({{ {} }}, {}) {{ ({}, {}) => {}.with_mut(|{}| {{ {} }}) }}",
        value, place, right, left, left, left, body));
  }

  MarkFresh();
}

std::string Converter::TruncateToBitInt(clang::QualType type,
                                        std::string value) const {
  auto *bit_int = type->castAs<clang::BitIntType>();
  unsigned size = ctx_.getTypeSize(type);
  if (bit_int->isUnsigned()) {
    auto mask = llvm::APInt::getLowBitsSet(size, bit_int->getNumBits());
    return std::format("(({}) & 0x{})", value, llvm::toString(mask, 16, false));
  }
  return std::format("((({0}) << {1}) >> {1})", value,
                     size - bit_int->getNumBits());
}

std::string Converter::TruncateToBitField(const clang::Expr *lhs,
                                          std::string value) const {
  if (IsPaddedBitInt(ctx_, lhs->getType()) && !lhs->getSourceBitField()) {
    return TruncateToBitInt(lhs->getType(), std::move(value));
  }
  auto *field = GetTruncatedBitField(lhs);
  return field ? TruncateToBitField(field, std::move(value)) : value;
}

std::string Converter::TruncateToBitField(const clang::FieldDecl *field,
                                          std::string value) const {
  auto width = field->getBitWidthValue();
  auto unused = ctx_.getTypeSize(field->getType()) - width;
  if (field->getType()->isUnsignedIntegerType()) {
    return std::format("(({}) & {:#x})", value,
                       llvm::maskTrailingOnes<uint64_t>(width));
  }
  // The highest bit of the field is its sign.
  return std::format("((({0}) << {1}) >> {1})", value, unused);
}

bool Converter::ConvertBitFieldIncAndDec(clang::UnaryOperator *expr) {
  auto *lhs = expr->getSubExpr();
  if (!expr->isIncrementDecrementOp() ||
      (!GetTruncatedBitField(lhs) && !GetPackedBitField(lhs) &&
       !IsPaddedBitInt(ctx_, lhs->getType()))) {
    return false;
  }
  bool block = !*keyword_unsafe_;
  PushBrace brace(*this, block);
  EmitUpdateOnce(lhs, "", "_", [&](const std::string &object) {
    auto read = ReadUpdated(lhs, object);
    auto update =
        WriteUpdated(lhs, object,
                     std::format("{}.wrapping_{}(1)", read,
                                 expr->isIncrementOp() ? "add" : "sub"));
    if (isVoid()) {
      return update;
    }
    return expr->isPrefix()
               ? update + read
               : std::format("let __old = {}; {} __old", read, update);
  });
  return true;
}

bool Converter::MayBePointedTo(const clang::VarDecl *var) {
  return boxed_vars_->contains(var);
}

bool Converter::EvaluatesValueFirst(const clang::Expr *lhs,
                                    const clang::Expr *rhs) {
  // The library doesn't depend on the order.
  const auto &src_mgr = ctx_.getSourceManager();
  if (TranslatedHeaders::Contains(
          src_mgr.getFilename(src_mgr.getExpansionLoc(lhs->getExprLoc())))) {
    return false;
  }
  if (!MayHaveSideEffects(ctx_, lhs)) {
    return false;
  }
  return MayHaveSideEffects(ctx_, rhs) ||
         (!GetAllVars(rhs).empty() && MayChangePlace(lhs, rhs));
}

bool Converter::MayChangePlace(const clang::Expr *expr,
                               const clang::Expr *lhs) {
  auto pointed_to = [this](const clang::VarDecl *var) {
    return MayBePointedTo(var);
  };
  return MayWriteToPlace(ctx_, expr, lhs, pointed_to);
}

bool Converter::MayBorrowWrittenObject(const clang::Expr *lhs) {
  auto pointed_to = [this](const clang::VarDecl *var) {
    return MayBePointedTo(var);
  };
  auto borrowed = [this](const clang::VarDecl *var) {
    return IsBorrowedWhileWriting(var);
  };

  return WriteMayMovePlace(ctx_, lhs, pointed_to, borrowed);
}

void Converter::EmitSetOrAssign(clang::Expr *lhs, std::string_view rhs) {
  StrCat(ConvertLValue(lhs), token::kAssign, rhs);
}

void Converter::EmitCompoundSetOrAssign(clang::Expr *lhs,
                                        [[maybe_unused]] clang::Expr *rhs,
                                        std::string_view value) {
  PushBrace brace(*this, !isVoid());
  EmitSetOrAssign(lhs, value);
  if (!isVoid()) {
    StrCat(token::kSemiColon, ConvertRValue(lhs));
  }
}

void Converter::ConvertBinaryOperator(clang::BinaryOperator *expr) {
  auto type = expr->getType();
  auto *lhs = expr->getLHS();
  auto *rhs = expr->getRHS();
  auto lhs_type = lhs->getType();
  auto rhs_type = rhs->getType();
  std::string_view opcode_as_string = expr->getOpcodeStr();

  if (auto *cmpd_assign_op =
          llvm::dyn_cast<clang::CompoundAssignOperator>(expr);
      cmpd_assign_op && IsComputedInOtherType(cmpd_assign_op)) {
    EmitCompoundSetOrAssign(lhs, rhs,
                            ConvertCompoundAssignValue(cmpd_assign_op));
  } else if (expr->isCommaOp()) {
    if (auto *literal =
            clang::dyn_cast<clang::IntegerLiteral>(rhs->IgnoreParens());
        literal && !isVoid()) {
      // A cast of the block would give its type to the literal.
      std::string effect;
      {
        PushExprKind push(*this, ExprKind::Void);
        effect = ToString(lhs);
      }
      EmitFresh(std::format("{{ {}; {} }}", effect,
                            getIntegerLiteral(literal, true)));
      return;
    }
    std::string effect;
    {
      PushExprKind push(*this, ExprKind::Void);
      ScopedValue outlive(temporaries_outlive_block_, true);
      effect = ToString(lhs);
    }

    ScopedValue outlive(temporaries_outlive_block_,
                        temporaries_outlive_block_ || MayReferToObject(rhs));

    // A block evaluates to a value, so the object that the right operand
    // designates is reached through a new pointer to it.
    if (isLValue() && !isRValue() && expr->isGLValue()) {
      EmitPointee(
          std::format("({{ {}; {} }})", effect, MakeFresh(ConvertPointer(rhs))),
          rhs->getType(), /*fresh=*/true);
      return;
    }

    if (ForwardsStorage(expr, rhs)) {
      in_place_.object_tail = nullptr;
    }
    PushBrace brace(*this);
    StrCat(effect, token::kSemiColon);
    if (isRValue() || (isLValue() && !expr->isGLValue())) {
      StrCat(ConvertFreshRValue(rhs));
    } else if (isAddrOf()) {
      StrCat(MakeFresh(ToString(rhs)));
    } else {
      Convert(rhs);
    }
  } else if (IsUnsignedArithOp(expr)) {
    bool compound = expr->isCompoundAssignmentOp();
    PushBrace brace(*this, compound && !isVoid());
    if (compound) {
      StrCat(ConvertLValue(lhs), token::kAssign);
    }
    {
      PushParen paren(*this);
      ConvertUnsignedArithOperand(lhs, type);
    }
    ConvertUnsignedArithBinaryOperator(expr, rhs);
    if (!compound) {
      MarkFresh();
    } else if (!isVoid()) {
      StrCat(token::kSemiColon, ConvertRValue(lhs));
    }
  } else if (expr->isAssignmentOp()) {
    if (expr->isCompoundAssignmentOp() && lhs_type->isPointerType() &&
        rhs_type->isIntegralOrEnumerationType()) {
      PushBrace brace(*this, !isVoid());
      Convert(lhs);
      StrCat(token::kAssign);
      {
        PushParen paren(*this);
        ConvertUnsignedArithOperand(lhs, type);
      }
      ConvertUnsignedArithBinaryOperator(expr, rhs);
      if (!isVoid()) {
        StrCat(token::kSemiColon, ConvertRValue(lhs));
      }
    } else {
      ConvertAssignment(lhs, rhs, opcode_as_string);
    }
  } else if (IsComparisonWithNullOp(expr)) {
    if (expr->getOpcode() == clang::BO_EQ) {
      ConvertEqualsNullPtr(lhs);
    } else {
      StrCat(token::kNot);
      PushParen paren(*this);
      ConvertEqualsNullPtr(lhs);
    }
  } else if (expr->isAdditiveOp() && type->isPointerType()) {
    auto [base, idx] = lhs_type->isPointerType() ? std::make_tuple(lhs, rhs)
                                                 : std::make_tuple(rhs, lhs);
    if (idx == lhs && idx->HasSideEffects(ctx_) && base->HasSideEffects(ctx_)) {
      // The operands are evaluated in the order that they are written in.
      StrCat(std::format("{{ let __offset = ({}) as isize; {}.offset(__offset)",
                         ConvertFreshRValue(idx), ConvertFreshPointer(base)));
      StrCat('}');
      MarkFresh();
      return;
    }
    ConvertPointerOffset(base, idx, expr->getOpcode() == clang::BO_Add);
  } else if (expr->isAdditiveOp() && lhs_type->isPointerType() &&
             rhs_type->isPointerType()) {
    {
      PushParen outer(*this);
      {
        PushParen inner(*this);
        Convert(lhs);
        StrCat(keyword::kAs, "usize");
      }
      StrCat(token::kDot, "wrapping_sub");
      {
        PushParen arg(*this);
        Convert(rhs);
        StrCat(keyword::kAs, "usize");
      }
      // Interpret the wrapping byte difference as signed before division.
      StrCat(".cast_signed()");
      // GNU C measures differences between void pointers in bytes.
      if (!lhs_type->isVoidPointerType()) {
        StrCat(token::kDiv);
        auto pointee_type_as_string = ConvertPointeeType(lhs_type);
        auto size_of_as_string =
            std::format("::std::mem::size_of::<{}>()", pointee_type_as_string);
        StrCat(size_of_as_string, ".cast_signed()");
      }
    }
    ConvertCast(type);
    MarkFresh();
  } else if (expr->isLogicalOp()) {
    // The operators of a chain associate to the left, and rustfmt takes too
    // long on deep parentheses.
    if (auto *chain =
            clang::dyn_cast<clang::BinaryOperator>(lhs->IgnoreImplicit());
        chain && chain->getOpcode() == expr->getOpcode()) {
      PushExprKind push(*this, ExprKind::RValue);
      ConvertBinaryOperator(chain);
    } else {
      PushParen paren(*this);
      ConvertBoolOperand(lhs);
    }
    StrCat(opcode_as_string);
    {
      PushParen paren(*this);
      ConvertBoolOperand(rhs);
    }
    MarkFresh();
  } else {
    ConvertGenericBinaryOperator(expr);
  }
}

std::string
Converter::ConvertCompoundAssignValue(clang::CompoundAssignOperator *expr,
                                      std::string_view lhs_value,
                                      std::string_view rhs_value) {
  // The operands have a value even if that of the assignment is unused, which
  // matters if the right one is an assignment too.
  PushExprKind push(*this, ExprKind::RValue);
  auto *lhs = expr->getLHS();
  auto computation_result_type = expr->getComputationResultType();
  if (lhs->getType()->isPointerType()) {
    return std::format(
        "({}).offset({}({} as isize))",
        lhs_value.empty() ? ConvertRValue(lhs) : std::string(lhs_value),
        expr->getOpcode() == clang::BO_SubAssign ? "-" : "", rhs_value);
  }

  if (computation_result_type->isAnyComplexType()) {
    std::string_view op = expr->getOpcodeStr();
    op.remove_suffix(1);
    auto value = ConvertScalarCast(lhs_value.empty() ? ConvertRValue(lhs)
                                                     : std::string(lhs_value),
                                   lhs->getType(), computation_result_type);
    return ConvertScalarCast(std::format("({} {} {})", value, op,
                                         rhs_value.empty()
                                             ? ConvertRValue(expr->getRHS())
                                             : std::string(rhs_value)),
                             computation_result_type, lhs->getType());
  }

  // The left operand is converted to the type of the computation, and its
  // result back, unless they are the same.
  bool cast = GetUnsafeTypeAsString(lhs->getType()) !=
              GetUnsafeTypeAsString(computation_result_type);
  // The value is assigned, so it needs no parentheses unless it is cast.
  bool is_bool = lhs->getType()->isBooleanType();
  Buffer buf(*this);
  {
    PushParen outer(*this, cast || is_bool);
    {
      PushParen inner(*this, cast);
      StrCat(lhs_value.empty() ? ConvertRValue(lhs) : lhs_value);
      if (cast) {
        ConvertCast(computation_result_type, lhs->getType());
      }
    }
    if (IsUnsignedArithOp(expr)) {
      ConvertUnsignedArithBinaryOperator(expr, expr->getRHS(), rhs_value);
    } else {
      std::string_view op = expr->getOpcodeStr();
      op.remove_suffix(1); // remove '=' from operator
      StrCat(op);
      if (rhs_value.empty()) {
        Convert(expr->getRHS(), computation_result_type);
      } else {
        StrCat(ConvertScalarCast(std::string(rhs_value),
                                 expr->getRHS()->getType(),
                                 computation_result_type));
      }
    }
  }
  if (is_bool) {
    StrCat(token::kDiff,
           computation_result_type->isFloatingType() ? "0.0" : "0");
  } else if (cast) {
    ConvertCast(lhs->getType());
  }
  return std::move(buf).str();
}

void Converter::ConvertGenericBinaryOperator(clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto *rhs = expr->getRHS();

  PushParen outer(*this);
  {
    PushParen lhs_paren(*this);
    Convert(lhs, GetOperandImplicitConversionTarget(ctx_, expr, lhs, rhs));
  }

  StrCat(expr->getOpcodeStr());

  {
    PushParen rhs_paren(*this);
    Convert(rhs, GetOperandImplicitConversionTarget(ctx_, expr, rhs, lhs));
  }
  MarkFresh();
}

bool Converter::IsReferenceType(const clang::Expr *expr) const {
  const auto *e = IgnoreTransparentStdCall(ctx_, expr->IgnoreParenImpCasts())
                      ->IgnoreParenImpCasts();
  if (const auto *cast = clang::dyn_cast<clang::ExplicitCastExpr>(e)) {
    // A cast that reinterprets an object makes a pointer to it, and any other
    // cast to a reference only rebinds its operand.
    return ReinterpretsObject(ctx_, cast) ||
           (cast->getTypeAsWritten()->isReferenceType() &&
            IsReferenceType(cast->getSubExpr()));
  }
  if (const auto *comma = clang::dyn_cast<clang::BinaryOperator>(e);
      comma && comma->isCommaOp()) {
    return IsReferenceType(comma->getRHS());
  }
  if (const auto *call = clang::dyn_cast<clang::CallExpr>(e)) {
    return !clang::isa<clang::CXXOperatorCallExpr>(call) &&
           GetReturnTypeOfFunction(call)->isReferenceType();
  }
  if (const auto *decl_ref = clang::dyn_cast<clang::DeclRefExpr>(e)) {
    if (auto *var = clang::dyn_cast<clang::VarDecl>(decl_ref->getDecl());
        var && IsAliasOfInit(ctx_, var)) {
      return IsReferenceType(var->getInit());
    }
    return GetDeclRefType(curr_function_, decl_ref, decl_ref->getDecl())
        ->isReferenceType();
  }
  if (const auto *member = clang::dyn_cast<clang::MemberExpr>(e)) {
    return member->getMemberDecl()->getType()->isReferenceType();
  }
  return false;
}

bool Converter::ConvertIncAndDec(clang::UnaryOperator *expr) {
  if (ConvertBitFieldIncAndDec(expr) || ConvertAtomicIncAndDec(expr)) {
    return true;
  }
  const char *method = GetIncDecMethod(expr->getOpcode());
  if (!method) {
    return false;
  }
  if (IsUnalignedField(expr->getSubExpr())) {
    auto ptr = NewTempName();
    auto value = NewTempName();
    StrCat(std::format("match {0} {{ {1} => {{ let mut {2} = "
                       "{1}.read_unaligned(); let __result = {3}{2}.{4}(); "
                       "{1}.write_unaligned({2}); {5} }} }}",
                       ConvertUnalignedPointer(expr->getSubExpr(), false), ptr,
                       value, expr->isPrefix() ? "*" : "", method,
                       expr->isPrefix() && isAddrOf() ? ptr : "__result"));
    MarkFresh();
    return true;
  }
  if (expr->isPrefix() && isAddrOf()) {
    auto ptr = ConvertFreshObject(expr->getSubExpr());
    auto name = NewTempName();
    StrCat(std::format("{{ let {0} = {1}; (*{0}).{2}(); {0} }}", name, ptr,
                       method));
    MarkFresh();
    return true;
  }
  bool deref_prefix = expr->isPrefix() && !isVoid();
  PushParen paren(*this, deref_prefix);
  if (deref_prefix) {
    StrCat(token::kStar);
  }
  {
    PushExprKind push(*this, ExprKind::LValue);
    Convert(expr->getSubExpr());
  }
  StrCat(std::format(".{}()", method));
  MarkFresh();
  return true;
}

// Truncates the unsigned result of the operator that was emitted at start. The
// overflow of a signed one is undefined.
void Converter::TruncateBitIntResult(const clang::Expr *expr, size_t start) {
  if (!expr->getType()->isUnsignedIntegerType() ||
      !IsPaddedBitInt(ctx_, expr->getType())) {
    return;
  }
  auto value = rs_code_->substr(start);
  rs_code_->resize(start);
  EmitFresh(TruncateToBitInt(expr->getType(), std::move(value)));
}

// The function that the pointer is to, if the expression names it.
static clang::Expr *GetPointeeFunction(clang::Expr *pointer) {
  if (!pointer->getType()->isFunctionPointerType()) {
    return nullptr;
  }
  pointer = pointer->IgnoreParenImpCasts();
  while (auto *unary = clang::dyn_cast<clang::UnaryOperator>(pointer)) {
    if (unary->getOpcode() != clang::UO_Deref &&
        unary->getOpcode() != clang::UO_AddrOf) {
      return nullptr;
    }
    pointer = unary->getSubExpr()->IgnoreParenImpCasts();
  }
  auto *ref = clang::dyn_cast<clang::DeclRefExpr>(pointer);
  return ref && clang::isa<clang::FunctionDecl>(ref->getDecl()) ? ref : nullptr;
}

bool Converter::VisitUnaryOperator(clang::UnaryOperator *expr) {
  // Like an assignment.
  std::optional<PushExprKind> result;
  if (!EmitsReprCForRecords() && (isAddrOf() || isLValue()) &&
      expr->isIncrementDecrementOp() && !expr->isGLValue()) {
    result.emplace(*this, ExprKind::RValue);
  }

  if (auto str = GetMappedAsString(expr); !str.empty()) {
    EmitFresh(str);
    return false;
  }

  if (ConvertIncAndDec(expr)) {
    return false;
  }

  auto start = rs_code_->size();
  auto opcode = expr->getOpcode();
  auto *sub_expr = expr->getSubExpr();
  if (opcode == clang::UO_Deref) {
    // The callee `*F` of a template parameter F is the function `*&f`.
    if (auto *function = GetPointeeFunction(sub_expr); function && isCallee()) {
      Convert(function);
      return false;
    }
    HideNullPointer(sub_expr);
  }
  switch (opcode) {
  case clang::UO_Extension:
  case clang::UO_Plus:
    Convert(sub_expr);
    break;
  case clang::UO_AddrOf: {
    if (expr->getType()->isMemberPointerType()) {
      ConvertMemberPtr(expr);
      break;
    }
    if (isCallee() && expr->getType()->isFunctionPointerType()) {
      Convert(sub_expr);
      break;
    }
    PushParen paren(*this);
    ConvertAddrOf(sub_expr, expr->getType());
    break;
  }
  case clang::UO_Deref:
    ConvertDeref(sub_expr);
    break;
  case clang::UO_Not:
    StrCat(token::kNot);
    Convert(sub_expr);
    MarkFresh();
    break;
  case clang::UO_LNot: {
    if (expr->getType()->isVectorType()) {
      EmitFresh(std::format("({}).lanes_eq(Default::default())",
                            ConvertFreshRValue(sub_expr)));
      return false;
    }
    bool needs_int_cast =
        expr->getType()->isIntegerType() && !expr->getType()->isBooleanType();
    PushParen paren_cast(*this, needs_int_cast);
    StrCat(token::kNot);
    {
      PushParen paren_operand(*this);
      ConvertBoolOperand(sub_expr);
    }
    if (needs_int_cast) {
      ConvertCast(expr->getType());
    }
    MarkFresh();
    break;
  }
  case clang::UO_Minus:
    if (auto *literal = clang::dyn_cast<clang::IntegerLiteral>(sub_expr)) {
      if (sub_expr->getType()->isUnsignedIntegerType()) {
        StrCat(std::format("(-{}_i{} as {})", getIntegerLiteral(literal, false),
                           ctx_.getTypeSize(expr->getType()),
                           GetUnsafeTypeAsString(expr->getType())));
      } else {
        StrCat(token::kMinus, getIntegerLiteral(literal, true));
      }
      MarkFresh();
      break;
    }
    if (expr->getType()->isUnsignedIntegerType()) {
      {
        PushParen paren(*this);
        Convert(sub_expr);
      }
      EmitFresh(".wrapping_neg()");
      break;
    }
    [[fallthrough]];
  default:
    StrCat(expr->getOpcodeStr(opcode));
    Convert(sub_expr);
    MarkFresh();
  }
  if (opcode == clang::UO_Minus || opcode == clang::UO_Not) {
    TruncateBitIntResult(expr, start);
  }
  return false;
}

bool Converter::VisitStmtExpr(clang::StmtExpr *expr) {
  auto *body = expr->getSubStmt();
  PushBrace brace(*this);
  if (IsGotoBlock(body)) {
    const clang::Stmt *value = nullptr;
    if (!expr->getType()->isVoidType()) {
      value = body->body_back();
      while (auto *label = clang::dyn_cast<clang::LabelStmt>(value)) {
        value = label->getSubStmt();
      }
      StrCat("let mut __value =", GetUnboxedDefaultAsString(expr->getType()),
             token::kSemiColon);
    }
    {
      ScopedValue result(block_value_, value);
      ConvertGotoBlock(body);
    }
    if (value) {
      StrCat("__value");
    }
    MarkFresh();
    return false;
  }
  for (auto *s : body->body()) {
    // The last expression is the value of the block, so it has no semicolon.
    auto *tail = clang::dyn_cast<clang::Expr>(s);
    if (tail && s == body->body_back()) {
      Convert(tail);
    } else {
      Convert(s);
    }
  }
  MarkFresh();
  return false;
}

bool Converter::ConvertLValueConditional(clang::ConditionalOperator *expr) {
  if (expr->isXValue() && (isRValue() || isLValue()) && !isFreshRValue()) {
    EmitDeref(ConvertPointer(expr), expr->getType());
    return true;
  }
  if (!expr->isGLValue() || expr->getType()->isFunctionType()) {
    return false;
  }
  // `&(c ? a : b)` -> `c ? &a : &b`. An array decays in each branch.
  if (isAddrOf() &&
      (expr->isXValue() || (isObject() && expr->getType()->isArrayType()))) {
    ScopedValue outlive(temporaries_outlive_block_, true);
    auto type = ToString(ctx_.getPointerType(expr->getType()));
    auto branch = [&](clang::Expr *arg) {
      PushBrace brace(*this);
      StrCat(ConvertPointerReceiver(arg, type, {}));
    };
    StrCat(keyword::kIf);
    ConvertIfCondition(expr->getCond());
    branch(expr->getTrueExpr());
    StrCat(keyword::kElse);
    branch(expr->getFalseExpr());
    MarkFresh();
    return true;
  }
  if (!expr->isLValue()) {
    return false;
  }
  if (isAddrOf()) {
    Convert(MakeConditionalAddrOf(ctx_, expr));
    return true;
  }
  // `(c ? a : b) = v` -> `*(c ? &a : &b) = v`, and an object that is copied is
  // not moved out of a branch. A constant that isn't odr-used is a value.
  auto is_constant = [](const clang::Expr *branch) {
    auto *ref =
        clang::dyn_cast<clang::DeclRefExpr>(branch->IgnoreParenImpCasts());
    return ref && ref->isNonOdrUse() != clang::NOUR_None;
  };
  if (isLValue() ||
      (isRValue() && !isVoid() && expr->getType()->isRecordType() &&
       !expr->getType().isTriviallyCopyableType(ctx_) &&
       !is_constant(expr->getTrueExpr()) &&
       !is_constant(expr->getFalseExpr()))) {
    Convert(MakeDeref(ctx_, MakeConditionalAddrOf(ctx_, expr)));
    return true;
  }
  return false;
}

// Declares a reference to the object, which is evaluated once, and returns an
// expression of it. A temporary ends with the full expression.
clang::Expr *Converter::BindObject(clang::Expr *object) {
  auto type = object->getType();
  auto reference = ctx_.getLValueReferenceType(type);
  auto loc = object->getExprLoc();
  clang::DeclContext *context = curr_function_;
  if (!context) {
    context =
        clang::BlockDecl::Create(ctx_, ctx_.getTranslationUnitDecl(), loc);
  }
  if (object->isPRValue()) {
    object = new (ctx_) clang::MaterializeTemporaryExpr(type, object, false);
  }
  auto *var = clang::VarDecl::Create(
      ctx_, context, loc, loc, &ctx_.Idents.get(NewTempName()), reference,
      ctx_.getTrivialTypeSourceInfo(reference, loc), clang::SC_None);
  bound_vars_[var] = {.by_value = false};
  std::string pointer;
  if (type->isArrayType()) {
    Buffer buf(*this);
    ConvertVarInit(reference, object);
    pointer = std::move(buf).str();
  } else {
    PushExprKind push(*this, ExprKind::Object);
    pointer = MakeFresh(ConvertPointerReceiver(
        object, ToString(ctx_.getPointerType(type)), {}));
  }
  StrCat(std::format("let {} = {};", GetNamedDeclAsString(var), pointer));
  return clang::DeclRefExpr::Create(ctx_, {}, {}, var, false, loc, type,
                                    clang::VK_LValue);
}

// `a ?: b` of GNU C evaluates a once.
bool Converter::VisitBinaryConditionalOperator(
    clang::BinaryConditionalOperator *expr) {
  auto *conditional = new (ctx_) clang::ConditionalOperator(
      expr->getCond(), expr->getQuestionLoc(), expr->getTrueExpr(),
      expr->getColonLoc(), expr->getFalseExpr(), expr->getType(),
      expr->getValueKind(), expr->getObjectKind());
  auto *common = expr->getCommon();
  if (!common->HasSideEffects(ctx_)) {
    Convert(conditional);
    return false;
  }
  // The place is that of a pointer, which the block can have as its value.
  if (expr->isLValue() && !isAddrOf() && !isVoid() &&
      (isLValue() || (expr->getType()->isRecordType() &&
                      !expr->getType().isTriviallyCopyableType(ctx_)))) {
    Convert(MakeDeref(ctx_, clang::UnaryOperator::Create(
                                ctx_, expr, clang::UO_AddrOf,
                                ctx_.getPointerType(expr->getType()),
                                clang::VK_PRValue, clang::OK_Ordinary,
                                expr->getExprLoc(), false,
                                clang::FPOptionsOverride())));
    return false;
  }
  auto *value = expr->getOpaqueValue();
  if (common->isGLValue() &&
      (common->getType()->isRecordType() || expr->isGLValue())) {
    ScopedValue outlive(temporaries_outlive_block_, true);
    PushBrace block(*this);
    opaque_objects_[value] = BindObject(common);
    value->setValueKind(clang::VK_LValue);
    Convert(conditional);
    return false;
  }
  PushBrace block(*this);
  auto name = NewTempName();
  StrCat(std::format("let {}{} = {};",
                     common->getType()->isRecordType() ? "mut " : "", name,
                     ConvertFreshRValue(common)));
  opaque_values_[value] =
      common->getType()->isPointerType() ? name + ".clone()" : name;
  Convert(conditional);
  opaque_values_.erase(value);
  return false;
}

namespace {
// Whether the value of the expression may be that of an assignment or of an
// increment, which has none in Rust, or a place, where the program doesn't use
// it.
bool IsAssignmentInBranch(const clang::Expr *expr) {
  expr = expr->IgnoreParenImpCasts();
  if (auto *conditional = clang::dyn_cast<clang::ConditionalOperator>(expr)) {
    return IsAssignmentInBranch(conditional->getTrueExpr()) ||
           IsAssignmentInBranch(conditional->getFalseExpr());
  }
  if (auto *block = clang::dyn_cast<clang::StmtExpr>(expr)) {
    auto *body = block->getSubStmt();
    auto *tail = body->body_empty()
                     ? nullptr
                     : clang::dyn_cast<clang::Expr>(body->body_back());
    return tail && IsAssignmentInBranch(tail);
  }
  if (auto *call = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr)) {
    return call->isAssignmentOp();
  }
  if (auto *unary = clang::dyn_cast<clang::UnaryOperator>(expr)) {
    return unary->isIncrementDecrementOp();
  }
  auto *binary = clang::dyn_cast<clang::BinaryOperator>(expr);
  return binary &&
         (binary->isAssignmentOp() ||
          (binary->isCommaOp() && IsAssignmentInBranch(binary->getRHS())));
}
} // namespace

bool Converter::VisitConditionalOperator(clang::ConditionalOperator *expr) {
  if (in_place_.expr == expr) {
    ConvertConditionalIntoStorage(expr);
    return false;
  }
  if (expr->getCond()->getType()->isVectorType()) {
    EmitFresh(std::format("({}).select({}, {})",
                          ConvertFreshRValue(expr->getCond()),
                          ConvertFreshRValue(expr->getTrueExpr()),
                          ConvertFreshRValue(expr->getFalseExpr())));
    return false;
  }
  if (ConvertLValueConditional(expr)) {
    return false;
  }
  ScopedValue outlive(temporaries_outlive_block_,
                      temporaries_outlive_block_ || MayReferToObject(expr));
  bool is_statement =
      expr->getType()->isVoidType() || (isVoid() && IsAssignmentInBranch(expr));
  auto branch = [&](clang::Expr *branch_expr) {
    PushBrace brace(*this);
    if (auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(branch_expr);
        cast && cast->getCastKind() == clang::CK_ToVoid) {
      branch_expr = cast->getSubExpr();
    }
    if (is_statement && !branch_expr->getType()->isVoidType()) {
      if (branch_expr->HasSideEffects(ctx_)) {
        Convert(static_cast<clang::Stmt *>(branch_expr));
      }
      return;
    }
    ConvertConditionalBranch(branch_expr, expr->getType());
    if (is_statement) {
      StrCat(token::kSemiColon);
    }
  };
  StrCat(keyword::kIf);
  ConvertIfCondition(expr->getCond());
  branch(expr->getTrueExpr());
  StrCat(keyword::kElse);
  branch(expr->getFalseExpr());
  return false;
}

void Converter::ConvertConditionalBranch(clang::Expr *expr,
                                         clang::QualType type) {
  Convert(expr, type);
}

std::string Converter::ConvertDeclRef(clang::Expr *expr,
                                      clang::ValueDecl *decl) {
  if (isAddrOf()) {
    clang::Expr *addrof_op = ToAddrOf(ctx_, expr);
    if (auto str = GetMappedAsString(addrof_op); !str.empty()) {
      return str;
    }
  }

  if (ShouldReplaceWithMappedBody(decl)) {
    if (auto str = GetMappedAsString(expr); !str.empty()) {
      if (RuleRegistry::ReturnsReference(expr) && !isAddrOf() &&
          !Mapper::IsRefExpr(ctx_, expr)) {
        return std::format("({}{})", GetPointerDerefPrefix(expr->getType()),
                           str);
      }
      return str;
    }
  }

  if (auto *function = decl->getAsFunction()) {
    if (auto method = clang::dyn_cast<clang::CXXMethodDecl>(function)) {
      if (method->isStatic()) {
        return GetFunctionRefName(method);
      }
      if (method->isExplicitObjectMemberFunction()) {
        return std::format("{}::{}", GetUFCSName(method),
                           GetMethodName(method));
      }
    }
    if (IsForeignFunction(function)) {
      return GetForeignFunction(function);
    }
    WarnIfUnmapped(function);
    return GetNamedDeclAsString(function->getCanonicalDecl());
  }

  if (auto enum_constant = clang::dyn_cast<clang::EnumConstantDecl>(decl)) {
    auto *type = llvm::cast<clang::EnumDecl>(enum_constant->getDeclContext());
    if (IsForeignEnum(type) ||
        (!type->getIdentifier() && !IsUserDefinedDecl(type))) {
      // Such as PTHREAD_MUTEX_RECURSIVE.
      return GetForeignEnumerator(enum_constant,
                                  expr->getType()->isEnumeralType()
                                      ? type->getIntegerType()
                                      : expr->getType());
    }
    auto name = EnumeratorName(enum_constant);
    if (!expr->getType()->isEnumeralType()) {
      return std::format("({} as i32)", name);
    }
    return name;
  }

  if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
      var && IsLibraryConstant(var)) {
    references_.insert(var);
    library_constants_.insert(var);
  } else if (var && IsGlobalVar(var)) {
    WarnIfUnmapped(var);
  }
  if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
      var && IsGlobalVar(var) && LazyStaticInit()) {
    return std::format("(*{})", GetLazyStatic(GetNamedDeclAsString(decl), var));
  }

  if (auto *var = clang::dyn_cast<clang::VarDecl>(decl)) {
    return GetVarPlace(var);
  }
  return GetNamedDeclAsString(decl);
}

// ts...[0].
bool Converter::VisitPackIndexingExpr(clang::PackIndexingExpr *expr) {
  return Convert(expr->getSelectedExpr());
}

bool Converter::VisitDeclRefExpr(clang::DeclRefExpr *expr) {
  if (auto param =
          clang::dyn_cast<clang::TemplateParamObjectDecl>(expr->getDecl());
      param && AsLambdaClass(param->getType())) {
    EmitFresh(GetDefaultAsString(param->getType()));
    return false;
  }

  if (auto init = AsLambdaUncapturedConstant(curr_function_, expr)) {
    ScopedValue constant(
        constant_evaluated_,
        HasConstantEvaluatedInit(ctx_,
                                 clang::cast<clang::VarDecl>(expr->getDecl())));
    PushParen paren(*this);
    Convert(init);
    return false;
  }

  if (auto *binding = clang::dyn_cast<clang::BindingDecl>(expr->getDecl());
      binding && !AsLambdaCaptureField(curr_function_, expr)) {
    Convert(binding->getBinding());
    return false;
  }

  if (auto var = clang::dyn_cast<clang::VarDecl>(expr->getDecl());
      var && IsAliasOfInit(ctx_, var)) {
    Convert(var->getInit());
    return false;
  }
  ConvertDeclRefValue(expr, expr->getDecl());
  return false;
}

void Converter::ConvertDeclRefValue(clang::Expr *expr, clang::ValueDecl *decl) {
  auto str = ConvertDeclRef(expr, decl);
  auto type = GetDeclRefType(curr_function_, expr, decl);

  if (type->getAs<clang::ReferenceType>() && !isAddrOf()) {
    EmitDeref(std::move(str), type.getNonReferenceType());
    SetValueFreshness(expr->getType());
    return;
  }

  if (auto *fn_decl = clang::dyn_cast<clang::FunctionDecl>(decl)) {
    if (isAddrOf()) {
      ConvertFunctionToFunctionPointer(fn_decl);
      return;
    }
    EmitFresh(str);
    return;
  }

  // A rule that returns a reference, like that of std::cout, gives a pointer.
  if (isAddrOf() && ShouldReplaceWithMappedBody(decl) &&
      RuleRegistry::GetExprRule(ctx_, expr) &&
      RuleRegistry::ReturnsReference(expr) && !Mapper::IsRefExpr(ctx_, expr)) {
    EmitFresh(str);
    return;
  }

  if (!type->getAs<clang::ReferenceType>() && isAddrOf()) {
    StrCat(token::kRef, type.isConstQualified() ? "" : keyword_mut_, str);
    MarkFresh();
    return;
  }

  StrCat(str);
  SetValueFreshness(expr->getType());
}

bool Converter::VisitParenExpr(clang::ParenExpr *expr) {
  if (ForwardsStorage(expr, expr->getSubExpr())) {
    Convert(expr->getSubExpr());
    return false;
  }
  auto *call = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr->getSubExpr());
  if (auto *bin = clang::dyn_cast<clang::BinaryOperator>(expr->getSubExpr());
      (bin && (bin->isCommaOp() || (bin->isAssignmentOp() && isVoid()))) ||
      (call && call->isAssignmentOp() && isVoid())) {
    Convert(expr->getSubExpr());
    return false;
  }

  // An expression without a value may be a statement, like that of abort().
  if (expr->getType()->isVoidType()) {
    PushBrace inner(*this);
    Convert(expr->getSubExpr());
    return false;
  }

  {
    PushParen inner(*this);
    Convert(expr->getSubExpr());
  }

  return false;
}

bool Converter::ConvertCXXOperatorCallExpr(clang::CXXOperatorCallExpr *expr) {
  switch (expr->getOperator()) {
  case clang::OverloadedOperatorKind::OO_Equal:
    ConvertObjectAssignment(expr->getArg(0), expr->getArg(1));
    break;
  case clang::OverloadedOperatorKind::OO_Star: {
    PushParen paren(*this);
    StrCat(token::kStar);
    Convert(expr->getArg(0));
    break;
  }
  case clang::OverloadedOperatorKind::OO_Arrow:
    Convert(expr->getArg(0));
    break;
  case clang::OverloadedOperatorKind::OO_Subscript: {
    auto *base = expr->getArg(0);
    auto *idx = expr->getArg(1);

    // A pointer to the element is a reference to it.
    std::optional<PushExprKind> place;
    if (isAddrOf()) {
      StrCat(token::kRef,
             expr->getType().isConstQualified() ? "" : keyword_mut_);
      place.emplace(*this, ExprKind::LValue);
    }

    // Rust borrows the container before computing the index, so an index that
    // reads the container, or that has side effects through anything the
    // container is reached through, is computed beforehand.
    const clang::ValueDecl *container = nullptr;
    if (!idx->HasSideEffects(ctx_)) {
      auto *inner = base->IgnoreParenImpCasts();
      if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(inner)) {
        container = ref->getDecl();
      } else if (auto *member = clang::dyn_cast<clang::MemberExpr>(inner)) {
        container = member->getMemberDecl();
      }
    }

    if (container ? GetAllVars(idx).contains(container)
                  : ReferToCommonVar(idx, base)) {
      std::string idx_str;
      {
        ScopedValue no_autoref(autoref_mut_, std::nullopt);
        idx_str = ConvertRValue(idx);
      }

      PushParen paren(*this);
      StrCat(token::kStar);
      PushBrace brace(*this);
      StrCat("let __idx =", idx_str);
      if (Mapper::Map(*this, idx->getType()) != "usize") {
        StrCat(keyword::kAs, "usize");
      }
      StrCat(token::kSemiColon, IsMutatingCall(expr) ? "&mut" : "&");

      ScopedValue autoref(autoref_mut_, IsMutatingCall(expr));
      Convert(IgnoreCastsOfSameClass(base));
      StrCat("[__idx]");
      SetValueFreshness(expr->getType());
      break;
    }

    ScopedValue autoref(autoref_mut_, IsMutatingCall(expr));
    ConvertArraySubscript(base, idx, expr->getType());
    break;
  }
  case clang::OverloadedOperatorKind::OO_Call:
    ConvertGenericCallExpr(expr);
    break;
  case clang::OverloadedOperatorKind::OO_Less:
    if (auto callee = expr->getDirectCallee()) {
      if (clang::isa<clang::CXXMethodDecl>(callee)) {
        Convert(expr->getArg(0));
        if (callee->isUserProvided()) {
          StrCat(token::kDot, GetOverloadedOperator(callee));
          PushParen paren(*this);
          StrCat(ConvertPointer(expr->getArg(1)));
        } else {
          StrCat(token::kLt);
          Convert(expr->getArg(1));
        }
      } else {
        StrCat(GetOverloadedOperator(callee));
        PushParen paren(*this);
        StrCat(ConvertFreshPointer(expr->getArg(0)), token::kComma,
               ConvertFreshPointer(expr->getArg(1)));
      }
    }
    MarkFresh();
    break;
  default:
    ReportUnsupported(
        llvm::Twine("no translation rule for 'operator") +
        clang::getOperatorSpelling(expr->getOperator()) + "' of '" +
        expr->getArg(0)->getType().getUnqualifiedType().getAsString() + "'");
  }
  return false;
}

std::string Converter::GetFieldAs(const clang::FieldDecl *field,
                                  std::string_view place) {
  return std::format("(&raw const {}).cast_mut().cast::<{}>()", place,
                     ToString(field->getType().getUnqualifiedType()));
}

bool Converter::VisitMemberExpr(clang::MemberExpr *expr) {
  ResolveBaseObject(expr);
  auto *member = expr->getMemberDecl();
  if (!member->isCXXInstanceMember()) {
    ConvertDeclRefValue(expr, member);
    return false;
  }
  if (expr->isArrow()) {
    HideNullPointer(expr->getBase());
  }

  if (auto field = clang::dyn_cast<clang::FieldDecl>(member);
      field && AsLambdaCapture(field)) {
    ConvertDeclRefValue(expr, member);
    return false;
  }

  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(member);
      method && IsMethodOnPtr(method) && !Mapper::Contains(ctx_, expr)) {
    SetUFCSReceiver(expr->getBase(), expr->isArrow(), method);
    StrCat(GetCalledMethodPath(method, expr));
    MarkFresh();
    return false;
  }

  std::string str;
  {
    Buffer buf(*this);
    // The reference is made to what the member refers to.
    std::optional<ScopedValue<std::optional<bool>>> no_autoref;
    if (member->getType()->isReferenceType()) {
      no_autoref.emplace(autoref_mut_, std::nullopt);
    }
    Converter::ConvertMemberExpr(expr);
    str = std::move(buf).str();
  }

  if (auto *field = clang::dyn_cast<clang::FieldDecl>(member);
      field && (IsObjectInUnion(field) || IsEmptyBase(field)) &&
      !Mapper::Contains(ctx_, expr)) {
    if (!expr->isArrow() && !expr->getBase()->isLValue()) {
      // A temporary is borrowed, as its address can't be taken.
      str = "*&" + str;
    }
    str = std::format("(*{})", GetFieldAs(field, str));
  }

  if (auto *field = clang::dyn_cast<clang::FieldDecl>(member);
      field && field->isMutable()) {
    auto *base = expr->getBase();
    auto object_type = expr->isArrow() ? base->getType()->getPointeeType()
                                       : base->getType().getNonReferenceType();
    if (!isRValue() && object_type.isConstQualified()) {
      if (isAddrOf()) {
        EmitFresh(std::format("(&raw const {}).cast_mut()", str));
        return false;
      }
      str = std::format("(*(&raw const {}).cast_mut())", str);
    }
  }

  if (isAddrOf()) {
    bool is_reference_type = member->getType()->isReferenceType();
    if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(member)) {
      is_reference_type |= method->getReturnType()->isReferenceType();
    }

    if (is_reference_type || RuleRegistry::ReturnsPointer(ctx_, expr)) {
      MarkNotFresh();
    } else {
      // An object in a union may not be constructed yet.
      auto *field = clang::dyn_cast<clang::FieldDecl>(member);
      if (IsUnalignedField(expr) || (field && IsObjectInUnion(field))) {
        StrCat("&raw", expr->getType().isConstQualified() ? keyword::kConst
                                                          : keyword_mut_);
      } else {
        StrCat(token::kRef,
               expr->getType().isConstQualified() ? "" : keyword_mut_);
      }
      MarkFresh();
    }
    StrCat(str);
    return false;
  }

  if (member->getType()->isReferenceType()) {
    EmitDeref(std::move(str), member->getType().getNonReferenceType());
    return false;
  }

  if (member->getType()->isFunctionPointerType()) {
    PushParen paren(*this);
    StrCat(str);
    SetValueFreshness(expr->getType());
    return false;
  }

  StrCat(str);
  if (clang::isa<clang::CXXMethodDecl>(member)) {
    MarkFresh();
  } else {
    SetValueFreshness(expr->getType());
  }
  return false;
}

void Converter::SetUFCSReceiver(clang::Expr *base, bool is_arrow,
                                const clang::CXXMethodDecl *method) {
  bool is_mut = MethodNeedsMutableReceiver(method);
  bool takes_pointer = TakesReferenceReceiver(method);
  if (clang::isa<clang::CXXThisExpr>(base->IgnoreParenImpCasts()) &&
      !AsLambdaOperatorCall(curr_function_)) {
    if (takes_pointer) {
      ufcs_receiver_ = ConvertFreshRValue(base);
      return;
    }
    if (!ThisIsRustPtr()) {
      ufcs_receiver_ = keyword::kSelfValue;
      return;
    }
  }
  Buffer buf(*this);
  PushExprKind push(*this, ExprKind::LValue);
  if (takes_pointer && (is_arrow || !IsTemporaryObject(ctx_, base))) {
    StrCat(is_mut ? "&raw mut" : "&raw const");
  } else {
    StrCat(is_mut ? "&mut" : "&");
  }
  if (is_arrow) {
    ConvertArrow(base);
  } else {
    Convert(base);
  }
  ufcs_receiver_ = std::move(buf).str();
}

void Converter::ConvertMemberExpr(clang::MemberExpr *expr) {
  ResolveBaseObject(expr);
  if (auto mapped = GetMappedAsString(expr); !mapped.empty()) {
    if (auto type = expr->getMemberDecl()->getType();
        IsReferenceToObject(type)) {
      mapped =
          std::format("({}.as_ptr() as {})", mapped,
                      ToString(ctx_.getPointerType(type->getPointeeType())));
    }
    if (RuleRegistry::ReturnsPointer(ctx_, expr) && !isAddrOf() &&
        !Mapper::IsRefExpr(ctx_, expr)) {
      PushParen paren(*this);
      StrCat(token::kStar, mapped);
    } else {
      StrCat(mapped);
    }
    return;
  }

  // A field of the result of a call is read in the block of the temporaries
  // of the arguments of the call.
  if (auto *call = GetFieldReadCall(expr);
      call && (!field_read_call_ || field_read_call_->call != call)) {
    FieldReadCall read{call, ""};
    std::string str;
    {
      ScopedValue push_read(field_read_call_, &read);
      Buffer buf(*this);
      ConvertMemberExpr(expr);
      str = std::move(buf).str();
    }
    if (read.temporary_bindings.empty()) {
      StrCat(str);
    } else {
      StrCat(std::format("{{ {} {} }}", read.temporary_bindings, str));
    }
    return;
  }

  bool in_storage = std::exchange(converts_bit_storage_, false);
  auto *member = expr->getMemberDecl();
  auto *base = expr->getBase();
  bool base_is_this = clang::isa<clang::CXXThisExpr>(base->IgnoreCasts()) &&
                      !ThisIsRustPtr() && !AsLambdaOperatorCall(curr_function_);
  bool bound_object = isAddrOf() && clang::isa<clang::MaterializeTemporaryExpr>(
                                        base->IgnoreImpCasts());
  PushExprKind push(*this, isLValue() ? ExprKind::LValue : ExprKind::RValue);
  if (base_is_this) {
    StrCat(keyword::kSelfValue);
  } else if (expr->isArrow()) {
    ConvertArrow(base);
  } else if (bound_object) {
    StrCat(DerefPtrExpr(ConvertFreshPointer(base), base->getType()));
  } else {
    Convert(base);
  }

  WarnIfUnmapped(member);
  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(member);
      method && IsOverloadedMethod(method)) {
    StrCat(token::kDot);
    StrCat(GetMethodName(method));
  } else if (member->getDeclName().isIdentifier()) {
    StrCat(token::kDot);
    auto *field = clang::dyn_cast<clang::FieldDecl>(member);
    if (field && IsPackedBitField(field)) {
      StrCat(GetBitStorage(field).name);
      if (!in_storage) {
        StrCat(token::kDot, "bits", GetBitsArgs(field), token::kCloseParen);
      }
      return;
    }
    StrCat(GetNamedDeclAsString(member));
  }
}

bool Converter::IsPackedBitField(const clang::FieldDecl *field) const {
  auto *record = field->getParent();
  return field->isBitField() && EmitsReprCForRecords() &&
         IsUserDefinedDecl(record);
}

BitStorage Converter::GetBitStorage(const clang::FieldDecl *field) const {
  auto offset = GetFieldByteOffset(field);
  bool in_union = field->getParent()->isUnion();
  for (auto &storage : GetBitStorages(field->getParent())) {
    if (in_union ? storage.before == field
                 : storage.offset <= offset &&
                       offset < storage.offset + storage.size) {
      return storage;
    }
  }
  llvm_unreachable("bit-field without storage");
}

std::string Converter::GetBitsArgs(const clang::FieldDecl *field) {
  auto offset = ctx_.getFieldOffset(field) - GetBitStorage(field).offset * 8;
  return std::format("::<{}>({}, {}", GetUnsafeTypeAsString(field->getType()),
                     offset, field->getBitWidthValue());
}

std::string Converter::WriteBitFieldOf(const std::string &receiver,
                                       const clang::FieldDecl *field,
                                       const std::string &value) {
  return std::format("(*{}).{}.set_bits{}, {});", receiver,
                     GetBitStorage(field).name, GetBitsArgs(field), value);
}

bool Converter::IsUnalignedField(const clang::Expr *expr) const {
  return EmitsReprCForRecords() && !expr->getSourceBitField() &&
         IsUnalignedPlace(ctx_, expr);
}

std::string Converter::ConvertUnalignedPointer(clang::Expr *expr,
                                               bool is_const) {
  return std::format("(&raw {} ({}))", is_const ? "const" : "mut",
                     ConvertLValue(expr));
}

std::string Converter::ReadUpdated(const clang::Expr *expr,
                                   const std::string &object) {
  if (IsUnalignedField(expr)) {
    return std::format("(&raw const {}).read_unaligned()", object);
  }
  auto *field = GetPackedBitField(expr);
  return field ? std::format("{}.bits{})", object, GetBitsArgs(field)) : object;
}

std::string Converter::WriteUpdated(const clang::Expr *expr,
                                    const std::string &object,
                                    const std::string &value) {
  if (IsUnalignedField(expr)) {
    return std::format("(&raw mut {}).write_unaligned({});", object, value);
  }
  auto *field = GetPackedBitField(expr);
  return field
             ? std::format("{}.set_bits{}, {});", object, GetBitsArgs(field),
                           value)
             : std::format("{} = {};", object, TruncateToBitField(expr, value));
}

bool Converter::DeferTemporaries(const clang::Expr *call,
                                 const TempMaterializationCtx *temps) {
  if (!temps || !field_read_call_ || field_read_call_->call != call) {
    return false;
  }
  field_read_call_->temporary_bindings = temps->temporary_bindings;
  return true;
}

// The call whose result expr reads a field of, through fields of fields.
const clang::Expr *Converter::GetFieldReadCall(const clang::MemberExpr *expr) {
  const clang::Expr *base = expr;
  while (auto *member = clang::dyn_cast<clang::MemberExpr>(base)) {
    if (member->isArrow()) {
      return nullptr;
    }
    base = member->getBase()->IgnoreParenImpCasts();
  }
  return clang::isa<clang::CallExpr>(base) ? base : nullptr;
}

bool Converter::ThisIsRustPtr() const {
  auto *method = clang::dyn_cast_or_null<clang::CXXMethodDecl>(curr_function_);
  return in_default_init_ ||
         (method && (GetRecordTrait(method) || IsMethodOnPtr(method) ||
                     clang::isa<clang::CXXConstructorDecl>(method)));
}

bool Converter::VisitCXXThisExpr(clang::CXXThisExpr *expr) {
  if (auto field = AsLambdaCaptureThis(curr_function_)) {
    auto name = GetNamedDeclAsString(field);
    EmitFresh(field->getType()->isPointerType()
                  ? name
                  : std::format("(&raw mut {})", name));
    return false;
  }
  if (ThisIsRustPtr()) {
    StrCat("this");
  } else {
    PushParen paren(*this);
    StrCat(keyword::kSelfValue, keyword::kAs, ToString(expr->getType()));
  }
  MarkFresh();
  return false;
}

bool Converter::VisitOpaqueValueExpr(clang::OpaqueValueExpr *expr) {
  if (auto awaiter = awaiters_.find(expr); awaiter != awaiters_.end()) {
    Convert(awaiter->second);
    return false;
  }
  if (auto value = opaque_values_.find(expr); value != opaque_values_.end()) {
    EmitFresh(value->second);
    return false;
  }
  if (auto *object = opaque_objects_.lookup(expr)) {
    Convert(object);
    return false;
  }
  // The common expression of an array init loop uses the indices of the
  // loops outside it.
  auto outer = array_init_outer_depth_.find(expr);
  if (outer == array_init_outer_depth_.end()) {
    Convert(expr->getSourceExpr());
    return false;
  }
  ScopedValue indices(array_init_indices_,
                      std::vector(array_init_indices_.begin(),
                                  array_init_indices_.begin() + outer->second));
  Convert(expr->getSourceExpr());
  return false;
}

bool Converter::VisitArrayInitIndexExpr(clang::ArrayInitIndexExpr *expr) {
  EmitFresh(array_init_indices_.back());
  return false;
}

bool Converter::VisitArrayInitLoopExpr(clang::ArrayInitLoopExpr *expr) {
  auto *common = expr->getCommonExpr();
  bool in_storage = BuildsInStorage(expr);
  // The array is evaluated once.
  if (auto *source = common->getSourceExpr();
      !opaque_objects_.contains(common) && source->HasSideEffects(ctx_) &&
      (!in_storage || in_place_.expr == expr)) {
    auto in_place = in_place_;
    PushBrace block(*this);
    opaque_objects_[common] = BindObject(source);
    in_place_ = std::move(in_place);
    Converter::VisitArrayInitLoopExpr(expr);
    opaque_objects_.erase(common);
    return false;
  }
  if (in_storage) {
    if (!ConvertInBlockStorage(expr)) {
      auto receiver = in_place_.receiver;
      array_init_outer_depth_[expr->getCommonExpr()] =
          array_init_indices_.size();
      ConvertElementsIntoStorage(receiver, 0, GetArraySize(expr->getType()),
                                 [&](std::string_view element) {
                                   ConvertIntoStorage(expr->getSubExpr(),
                                                      std::string(element));
                                 });
    }
    return false;
  }
  StrCat(std::format("std::array::from_fn::<_, {}, _>",
                     GetArraySize(expr->getType())));
  PushParen paren(*this);
  auto depth = array_init_indices_.size();
  array_init_outer_depth_[expr->getCommonExpr()] = depth;
  ScopedPush index(array_init_indices_,
                   depth == 0 ? "__i" : std::format("__i{}", depth + 1));
  StrCat(std::format("|{}: usize|", array_init_indices_.back()));
  ConvertVarInit(expr->getSubExpr()->getType(), expr->getSubExpr());
  MarkFresh();
  return false;
}

// The vectors in the list of an OpenCL vector give all their elements.
void Converter::ConvertVectorInitList(clang::InitListExpr *expr) {
  auto *type = expr->getType()->castAs<clang::VectorType>();
  auto name = GetUnsafeTypeAsString(expr->getType());
  std::string lanes;
  std::string vectors;
  unsigned count = 0;
  for (auto *init : expr->inits()) {
    auto value = ConvertFreshRValue(init);
    if (auto *part = init->getType()->getAs<clang::VectorType>()) {
      if (part->getNumElements() == type->getNumElements()) {
        StrCat(value);
        return;
      }
      auto var = std::format("__part{}", count);
      vectors += std::format("let {} = {}; ", var, value);
      for (unsigned i = 0; i < part->getNumElements(); ++i, ++count) {
        lanes += std::format("{}[{}], ", var, i);
      }
    } else {
      lanes += value + ", ";
      ++count;
    }
  }
  auto vector = std::format(
      "<{}>::{}([{}])", name,
      count == type->getNumElements() ? "new" : "from_first", lanes);
  StrCat(vectors.empty() ? vector : std::format("{{ {}{} }}", vectors, vector));
}

bool Converter::VisitExtVectorElementExpr(clang::ExtVectorElementExpr *expr) {
  llvm::SmallVector<uint32_t, 4> lanes;
  expr->getEncodedElementAccess(lanes);
  auto *base = expr->getBase();
  auto loc = expr->getBeginLoc();
  if (expr->isArrow()) {
    base = clang::UnaryOperator::Create(
        ctx_, base, clang::UO_Deref, base->getType()->getPointeeType(),
        clang::VK_LValue, clang::OK_Ordinary, loc, /*CanOverflow=*/false,
        clang::FPOptionsOverride());
  }
  if (lanes.size() == 1) {
    ConvertArraySubscript(base,
                          clang::IntegerLiteral::Create(
                              ctx_, llvm::APInt(32, lanes[0]), ctx_.IntTy, loc),
                          expr->getType());
    return false;
  }
  if (!isRValue() && (isLValue() || isAddrOf())) {
    ReportUnsupported("a pointer to several elements of a vector");
  }
  EmitFresh(std::format(
      "<{}>::pick({}, [{}])", GetUnsafeTypeAsString(expr->getType()),
      ConvertFreshRValue(base),
      llvm::join(llvm::map_range(
                     lanes, [](uint32_t lane) { return std::to_string(lane); }),
                 ", ")));
  return false;
}

bool Converter::VisitShuffleVectorExpr(clang::ShuffleVectorExpr *expr) {
  std::string indices;
  for (unsigned i = 2; i < expr->getNumSubExprs(); ++i) {
    auto index = expr->getShuffleMaskIdx(i - 2).getSExtValue();
    // The element of the index -1 has any value.
    indices += std::format("{}, ", index < 0 ? 0 : index);
  }
  EmitFresh(std::format("<{}>::shuffle({}, {}, [{}])",
                        GetUnsafeTypeAsString(expr->getType()),
                        ConvertFreshRValue(expr->getExpr(0)),
                        ConvertFreshRValue(expr->getExpr(1)), indices));
  return false;
}

bool Converter::VisitConvertVectorExpr(clang::ConvertVectorExpr *expr) {
  EmitFresh(std::format("<{}>::convert_from({})",
                        GetUnsafeTypeAsString(expr->getType()),
                        ConvertFreshRValue(expr->getSrcExpr())));
  return false;
}

// Those of vectors whose translation differs from that of scalars.
bool Converter::ConvertVectorOperator(clang::BinaryOperator *expr) {
  auto *lhs = expr->getLHS();
  auto *rhs = expr->getRHS();
  if (!lhs->getType()->isVectorType()) {
    return false;
  }
  if (auto *lanes =
          clang::dyn_cast<clang::ExtVectorElementExpr>(lhs->IgnoreParens());
      lanes && expr->getOpcode() == clang::BO_Assign && !lanes->isArrow()) {
    llvm::SmallVector<uint32_t, 4> indices;
    lanes->getEncodedElementAccess(indices);
    std::string list;
    for (auto index : indices) {
      list += std::format("{}, ", index);
    }
    auto value = ConvertFreshRValue(rhs);
    PushBrace brace(*this);
    StrCat(std::format("let __lanes = {};", value));
    {
      PushExprKind push(*this, ExprKind::LValue);
      Convert(lanes->getBase());
    }
    StrCat(std::format(".put([{}], __lanes);", list));
    if (!isVoid()) {
      StrCat("__lanes");
    }
    return true;
  }
  // Both operands are evaluated, unlike those of scalars.
  if (expr->isLogicalOp()) {
    EmitFresh(std::format("(({}).lanes_ne(Default::default()) {} "
                          "({}).lanes_ne(Default::default()))",
                          ConvertFreshRValue(lhs),
                          expr->getOpcode() == clang::BO_LAnd ? "&" : "|",
                          ConvertFreshRValue(rhs)));
    return true;
  }
  if (!expr->isComparisonOp()) {
    return false;
  }
  auto name = expr->getOpcode() == clang::BO_EQ   ? "eq"
              : expr->getOpcode() == clang::BO_NE ? "ne"
              : expr->getOpcode() == clang::BO_LT ? "lt"
              : expr->getOpcode() == clang::BO_LE ? "le"
              : expr->getOpcode() == clang::BO_GT ? "gt"
                                                  : "ge";
  EmitFresh(std::format("({}).lanes_{}({})", ConvertFreshRValue(lhs), name,
                        ConvertFreshRValue(rhs)));
  return true;
}

// The casts to and from vectors.
bool Converter::ConvertVectorCast(clang::CastExpr *expr) {
  auto *sub_expr = expr->getSubExpr();
  auto type = expr->getType();
  if (expr->getCastKind() == clang::CK_VectorSplat) {
    EmitFresh(std::format("<{}>::splat({})", GetUnsafeTypeAsString(type),
                          ConvertFreshRValue(sub_expr)));
    return true;
  }
  if (expr->getCastKind() != clang::CK_BitCast ||
      (!type->isVectorType() && !sub_expr->getType()->isVectorType())) {
    return false;
  }
  auto from = GetUnsafeTypeAsString(sub_expr->getType());
  auto to = GetUnsafeTypeAsString(type);
  auto value = ConvertFreshRValue(sub_expr);
  EmitFresh(from == to ? value
                       : std::format("::libcc2rs::bit_cast::<{}, {}>({})", from,
                                     to, value));
  return true;
}

bool Converter::VisitInitListExpr(clang::InitListExpr *expr) {
  auto *syntactic = expr->isSyntacticForm() ? expr : expr->getSyntacticForm();
  if (auto form = expr->getSemanticForm())
    expr = form;
  if (in_place_.expr == syntactic) {
    in_place_.expr = expr;
  }

  if (expr->isTransparent()) {
    ForwardsStorage(expr, expr->getInit(0));
    if (expr->isPRValue() && expr->getType()->isScalarType()) {
      Convert(expr->getInit(0), expr->getType());
    } else {
      Convert(expr->getInit(0));
    }
    return false;
  }

  if (BuildsInStorage(expr)) {
    if (!ConvertInBlockStorage(expr)) {
      auto receiver = in_place_.receiver;
      ConvertInitListIntoStorage(expr, receiver);
    }
    return false;
  }

  auto qual_type = expr->getType();
  if (qual_type->isVectorType()) {
    ConvertVectorInitList(expr);
  } else if (qual_type->isAnyComplexType() && expr->getNumInits() == 2) {
    StrCat(std::format("::libcc2rs::Complex::new({}, {})",
                       ConvertFreshRValue(expr->getInit(0)),
                       ConvertFreshRValue(expr->getInit(1))));
  } else if (qual_type->isScalarType()) {
    ConvertScalarInitList(expr);
  } else if (qual_type->isRecordType()) {
    ConvertRecordInitList(expr, syntactic->getNumInits() == 0);
  } else if (IsInitExprOfStringLiteral(expr)) {
    Convert(expr->getInit(0)->IgnoreParenImpCasts());
  } else {
    ConvertArrayInitList(expr);
  }
  MarkFresh();
  return false;
}

bool Converter::VisitCXXParenListInitExpr(clang::CXXParenListInitExpr *expr) {
  auto *list = new (ctx_) clang::InitListExpr(
      ctx_, expr->getBeginLoc(), expr->getInitExprs(), expr->getEndLoc(),
      /*isExplicit=*/false);
  list->setType(expr->getType());
  if (auto *field = expr->getInitializedFieldInUnion()) {
    list->setInitializedFieldInUnion(field);
  } else if (auto *filler = expr->getArrayFiller()) {
    list->setArrayFiller(filler);
  }
  if (in_place_.expr == expr) {
    in_place_.expr = list;
  }
  Convert(list);
  return false;
}

void Converter::ConvertScalarInitList(clang::InitListExpr *expr) {
  assert(expr->getNumInits() < 2 && "Excess elements in scalar initializer");
  if (expr->getNumInits() > 0) {
    ConvertVarInit(expr->getType(), expr->getInit(0));
  } else {
    StrCat(GetDefaultAsString(expr->getType()));
  }
}

namespace {
// Whether all the scalars that the list initializes are zero.
bool IsZeroInitList(const clang::InitListExpr *list, clang::ASTContext &ctx) {
  return llvm::all_of(list->inits(), [&](const clang::Expr *init) {
    init = init->IgnoreParenImpCasts();
    if (auto *inner = clang::dyn_cast<clang::InitListExpr>(init)) {
      return IsZeroInitList(inner, ctx);
    }
    if (clang::isa<clang::ImplicitValueInitExpr>(init)) {
      return true;
    }
    clang::Expr::EvalResult value;
    return !init->isValueDependent() && init->EvaluateAsRValue(value, ctx) &&
           value.Val.isInt() && value.Val.getInt() == 0;
  });
}

// The value of the last scalar that isn't zero.
int64_t GetLastNonZero(const clang::InitListExpr *list,
                       clang::ASTContext &ctx) {
  for (auto *init : llvm::reverse(list->inits())) {
    init = init->IgnoreParenImpCasts();
    if (auto *inner = clang::dyn_cast<clang::InitListExpr>(init)) {
      if (auto value = GetLastNonZero(inner, ctx)) {
        return value;
      }
      continue;
    }
    clang::Expr::EvalResult value;
    if (!clang::isa<clang::ImplicitValueInitExpr>(init) &&
        !init->isValueDependent() && init->EvaluateAsRValue(value, ctx) &&
        value.Val.isInt() && value.Val.getInt() != 0) {
      return value.Val.getInt().getExtValue();
    }
  }
  return 0;
}

// The bytes of a list for struct in6_addr, as in IN6ADDR_LOOPBACK_INIT, or
// nothing for others.
std::string GetAddressBytes(const clang::InitListExpr *list,
                            clang::ASTContext &ctx) {
  if (list->getType()->getAsRecordDecl()->getName() != "in6_addr" ||
      list->getNumInits() != 1) {
    return {};
  }
  auto *in_union = clang::dyn_cast<clang::InitListExpr>(list->getInit(0));
  auto *bytes = in_union && in_union->getNumInits() == 1
                    ? clang::dyn_cast<clang::InitListExpr>(in_union->getInit(0))
                    : nullptr;
  if (!bytes || !bytes->getType()->isArrayType() ||
      ctx.getTypeSize(ctx.getBaseElementType(bytes->getType())) != 8) {
    return {};
  }
  std::string values;
  for (unsigned i = 0; i < 16; ++i) {
    clang::Expr::EvalResult value;
    if (i < bytes->getNumInits()) {
      auto *init = bytes->getInit(i);
      if (init->isValueDependent() || !init->EvaluateAsInt(value, ctx)) {
        return {};
      }
    }
    values += std::format(
        "{}, ", value.Val.isInt() ? value.Val.getInt().getZExtValue() : 0);
  }
  return values;
}

// The function of the runtime for the initializers of locks that aren't of the
// default kind, such as PTHREAD_RECURSIVE_MUTEX_INITIALIZER_NP, or nothing.
llvm::StringRef GetLockInitializer(const clang::RecordDecl *record) {
  auto *name = record->getTypedefNameForAnonDecl();
  return !name                                   ? ""
         : name->getName() == "pthread_mutex_t"  ? "mutex_of_kind"
         : name->getName() == "pthread_rwlock_t" ? "rwlock_of_kind"
                                                 : "";
}
} // namespace

void Converter::ConvertRecordInitList(clang::InitListExpr *expr,
                                      bool is_empty) {
  auto qual_type = expr->getType();
  auto *cxx = qual_type->getAsCXXRecordDecl();
  if (is_empty && (!cxx || cxx->isUnion() || !IsUserDefinedDecl(cxx) ||
                   cxx->hasTrivialDefaultConstructor())) {
    StrCat(GetDefaultAsString(qual_type));
    return;
  }
  if (auto str = GetMappedAsString(expr, expr->getInits(), expr->getNumInits());
      !str.empty()) {
    StrCat(str);
    return;
  }

  const auto *record = qual_type->getAsRecordDecl();
  if (!IsUserDefinedDecl(record)) {
    // The fields of an opaque type, such as pthread_mutex_t, have no rule.
    if (!cxx || cxx->isCLike()) {
      if (IsZeroInitList(expr, ctx_)) {
        StrCat(GetDefaultAsString(qual_type));
        return;
      }
      if (auto bytes = GetAddressBytes(expr, ctx_); !bytes.empty()) {
        StrCat(std::format("libcc2rs::{}in6addr_of([{}])",
                           *keyword_unsafe_ ? "unsafe_" : "", bytes));
        return;
      }
      if (auto lock = GetLockInitializer(record); !lock.empty()) {
        StrCat(std::format("libcc2rs::{}{}({})",
                           *keyword_unsafe_ ? "unsafe_" : "", lock.str(),
                           GetLastNonZero(expr, ctx_)));
        return;
      }
    }
    ConvertLibraryRecordInitList(expr);
    return;
  }
  if (record->isUnion()) {
    auto *field = expr->getInitializedFieldInUnion();
    assert(field && expr->getNumInits() == 1);
    ConvertUnionValue(qual_type, field, expr->getInit(0));
    return;
  }
  StrCat(GetUnsafeTypeAsString(qual_type));
  PushBrace brace(*this);
  unsigned i = 0;
  ConvertFieldValues(record, [&](const clang::FieldDecl *) {
    return i < expr->getNumInits() ? expr->getInit(i++) : nullptr;
  });
}

void Converter::ConvertFieldValues(
    const clang::RecordDecl *record,
    llvm::function_ref<clang::Expr *(const clang::FieldDecl *)> get_init) {
  if (HasEmptyField(record)) {
    StrCat("__empty: EmptyObject::new(),");
  }
  auto storages = GetPackedBitStorages(record);
  auto emit_storage = [&](const clang::FieldDecl *before) {
    for (const auto &storage : storages) {
      if (storage.before == before) {
        StrCat(std::format("{}: [0u8; {}]", storage.name, storage.size));
        return true;
      }
    }
    return false;
  };
  bool in_storage = false;
  for (const auto *field : GetAllFields(record)) {
    bool packed = IsPackedBitField(field);
    if (in_storage && !packed) {
      StrCat(token::kComma);
      in_storage = false;
    }
    in_storage |= emit_storage(field);
    if (packed) {
      StrCat(token::kDot, "with_bits", GetBitsArgs(field), token::kComma);
      ConvertFieldInit(field, get_init(field));
      StrCat(token::kCloseParen);
      continue;
    }
    if (in_storage) {
      StrCat(token::kComma);
      in_storage = false;
    }
    StrCat(GetNamedDeclAsString(field), token::kColon);
    if (IsEmptyBase(field)) {
      StrCat("EmptyBase::new");
      PushParen paren(*this);
      ConvertFieldInit(field, get_init(field));
    } else {
      ConvertFieldInit(field, get_init(field));
    }
    StrCat(token::kComma);
  }
  if (in_storage) {
    StrCat(token::kComma);
  }
  if (emit_storage(nullptr)) {
    StrCat(token::kComma);
  }
}

namespace {
// Whether expr is a side-effect-free constant equal to the value-initialized
// (zero) value of its type, i.e., the value of an ImplicitValueInitExpr.
bool IsZeroValue(const clang::Expr *expr, const clang::ASTContext &ctx) {
  clang::Expr::EvalResult result;
  if (expr->isValueDependent() || !expr->EvaluateAsRValue(result, ctx) ||
      result.HasSideEffects) {
    return false;
  }
  const auto &val = result.Val;
  if (val.isInt()) {
    return val.getInt().isZero();
  }
  if (val.isFloat()) {
    return val.getFloat().isPosZero();
  }
  return false;
}
} // namespace

// The fields of a record of the library, like struct tm, need not be those of
// its translation, so only the ones with a value are set.
void Converter::ConvertLibraryRecordInitList(clang::InitListExpr *expr) {
  auto type = expr->getType();
  PushParen paren(*this);
  PushBrace brace(*this);
  StrCat(std::format("let mut __record: {} = {};", GetUnsafeTypeAsString(type),
                     GetDefaultAsString(type)));
  auto set_field = [&](const clang::FieldDecl *field, clang::Expr *init) {
    if (clang::isa<clang::ImplicitValueInitExpr>(init) ||
        IsZeroValue(init, ctx_)) {
      return;
    }
    StrCat(std::format("__record.{} =", GetNamedDeclAsString(field)));
    ConvertLibraryFieldInit(field->getType(), init);
    StrCat(token::kSemiColon);
  };
  if (type->isUnionType()) {
    set_field(expr->getInitializedFieldInUnion(), expr->getInit(0));
  } else {
    unsigned i = 0;
    for (const auto *field : GetAllFields(type->getAsRecordDecl())) {
      if (i < expr->getNumInits()) {
        set_field(field, expr->getInit(i++));
      }
    }
  }
  StrCat("__record");
}

void Converter::ConvertUnionValue(clang::QualType type,
                                  const clang::FieldDecl *field,
                                  clang::Expr *init) {
  StrCat(GetUnsafeTypeAsString(type));
  PushBrace brace(*this);
  StrCat(GetNamedDeclAsString(field), token::kColon);
  if (IsPackedBitField(field)) {
    StrCat(std::format("[0_u8; {}].with_bits{},", GetBitStorage(field).size,
                       GetBitsArgs(field)));
    ConvertFieldInit(field, init);
    StrCat(token::kCloseParen);
  } else if (IsObjectInUnion(field)) {
    StrCat("::std::mem::ManuallyDrop::new");
    PushParen paren(*this);
    ConvertFieldInit(field, init);
  } else {
    ConvertFieldInit(field, init);
  }
}

std::string Converter::GetUnionMemberReceiver(const clang::FieldDecl *field,
                                              std::string_view receiver) {
  auto place = std::format("(*{}).{}", receiver, GetNamedDeclAsString(field));
  return IsObjectInUnion(field) ? GetFieldAs(field, place)
                                : std::format("&raw mut {}", place);
}

// Initializes the union at receiver, which is written by write, with init as
// its active member.
void Converter::EmitUnionInit(
    clang::QualType type, const clang::FieldDecl *field, clang::Expr *init,
    const std::string &receiver,
    llvm::function_ref<std::string(const std::string &)> write) {
  if (init && BuildsInStorage(init)) {
    StrCat(write(GetZeroUnionAsString(type)));
    ConstructInPlace(init, GetUnionMemberReceiver(field, receiver));
    return;
  }
  std::string value;
  std::string declarations;
  {
    ScopedValue scope(initializer_temporaries_, &declarations);
    Buffer buf(*this);
    ConvertUnionValue(type, field, init);
    value = std::move(buf).str();
  }
  StrCat(declarations.empty()
             ? write(value)
             : std::format("{{ {}{} }}", declarations, write(value)));
}

void Converter::EmitUnionConstructorInit(
    const clang::CXXConstructorDecl *decl) {
  auto *record = decl->getParent();
  auto type = clang::QualType(ctx_.getCanonicalTagType(record));
  auto write = [](const std::string &value) {
    return std::format("this.write({});", value);
  };
  for (auto *field : record->fields()) {
    for (const auto *init : decl->inits()) {
      if (init->getAnyMember() &&
          (init->getMember() == field ||
           (init->isIndirectMemberInitializer() &&
            init->getIndirectMember()->chain().front() == field))) {
        EmitUnionInit(type, field, GetFieldInitializer(decl, field),
                      GetDelegatingReceiver(), write);
        return;
      }
    }
  }
  StrCat(write(GetZeroUnionAsString(type)));
}

bool Converter::IsBroadcastArrayInitList(clang::InitListExpr *expr) {
  auto *arr_ty = ctx_.getAsConstantArrayType(expr->getType());
  if (!arr_ty || arr_ty->getSize().ule(1) || !expr->hasArrayFiller() ||
      !TypeIsCopyable(arr_ty->getElementType())) {
    return false;
  }
  auto *filler = expr->getArrayFiller();
  if (filler->HasSideEffects(ctx_)) {
    return false;
  }
  // Explicit initializers must have the same value as the filler. This can
  // only be checked for a value-initialized filler, e.g., int a[10] = {0};
  if (expr->getNumInits() == 0) {
    return true;
  }
  return clang::isa<clang::ImplicitValueInitExpr>(filler) &&
         llvm::all_of(expr->inits(), [&](const clang::Expr *init) {
           return IsZeroValue(init, ctx_);
         });
}

// Whether the list is too long to be written as the elements of an array, as
// most of them aren't in the source.
bool Converter::HasManyImplicitElements(clang::InitListExpr *expr) {
  static constexpr uint64_t kManyElements = 1000;
  auto *type = ctx_.getAsConstantArrayType(expr->getType());
  return type && expr->hasArrayFiller() &&
         type->getZExtSize() - expr->getNumInits() >= kManyElements &&
         llvm::none_of(expr->inits(),
                       [&](const clang::Expr *init) {
                         return init->HasSideEffects(ctx_) ||
                                !init->isConstantInitializer(ctx_, false);
                       }) &&
         !expr->getArrayFiller()->HasSideEffects(ctx_);
}

// The value of element __n of the array that a list initializes.
std::string Converter::GetElementOfList(clang::InitListExpr *expr) {
  Buffer buf(*this);
  auto type = ctx_.getAsArrayType(expr->getType())->getElementType();
  StrCat("match __n");
  {
    PushBrace arms(*this);
    size_t index = 0;
    for (auto *init : expr->inits()) {
      StrCat(std::format("{} => ", index++));
      ConvertVarInit(type, init);
      StrCat(token::kComma);
    }
    StrCat("_ => ");
    ConvertVarInit(type, expr->getArrayFiller());
  }
  return std::move(buf).str();
}

void Converter::ConvertArrayInitList(clang::InitListExpr *expr) {
  if (!IsBroadcastArrayInitList(expr) && HasManyImplicitElements(expr)) {
    StrCat(std::format("::std::array::from_fn::<_, {}, _>(|__n| {})",
                       GetArraySize(expr->getType()), GetElementOfList(expr)));
    return;
  }
  PushBracket bracket(*this);
  auto element_type = ctx_.getAsArrayType(expr->getType())->getElementType();
  if (IsBroadcastArrayInitList(expr)) {
    // All elements have the same Copy value: emit [filler; N].
    ConvertVarInit(element_type, expr->getArrayFiller());
    auto size = ctx_.getAsConstantArrayType(expr->getType())->getSize();
    StrCat(std::format("; {}", GetNumAsString(size).c_str()));
    return;
  }
  for (auto *init : expr->inits()) {
    ConvertVarInit(element_type, init);
    StrCat(token::kComma);
  }
  if (expr->hasArrayFiller()) {
    if (auto arr_ty = ctx_.getAsConstantArrayType(expr->getType())) {
      for (unsigned i = 0;
           i < arr_ty->getSize().getZExtValue() - expr->getNumInits(); ++i) {
        ConvertVarInit(expr->getArrayFiller()->getType(),
                       expr->getArrayFiller());
        StrCat(token::kComma);
      }
    }
  }
}

bool Converter::VisitCompoundLiteralExpr(clang::CompoundLiteralExpr *expr) {
  auto record = expr->getType()->getAsRecordDecl();
  if (!record || !record->hasAttr<clang::TransparentUnionAttr>()) {
    Convert(expr->getInitializer());
    return false;
  }
  auto init = clang::cast<clang::InitListExpr>(expr->getInitializer());
  assert(init->getNumInits() == 1);
  PushExprKind push(*this, ExprKind::RValue);
  Convert(init->getInit(0));
  return false;
}

bool Converter::VisitArraySubscriptExpr(clang::ArraySubscriptExpr *expr) {
  auto *base = expr->getBase();
  if (base->IgnoreParenImpCasts()->getType()->isPointerType() ||
      clang::isa<clang::StringLiteral>(base->IgnoreParenImpCasts())) {
    ConvertPointerSubscript(expr);
  } else {
    ConvertArraySubscript(base, expr->getIdx(), expr->getType());
  }
  return false;
}

bool Converter::VisitCXXNullPtrLiteralExpr(clang::CXXNullPtrLiteralExpr *expr) {
  EmitNullPointer();
  return false;
}

void Converter::EmitNullPointer() { EmitFresh("std::ptr::null_mut()"); }

void Converter::EmitTypedNullPointer(clang::QualType type) {
  auto pointee = type->getPointeeType();
  EmitFresh(std::format("::std::ptr::null_mut::<{}>()",
                        pointee->isVoidType() ? "::libc::c_void"
                                              : ToStringBase(pointee)));
}

bool Converter::VisitVAArgExpr(clang::VAArgExpr *expr) {
  auto va_list_expr = expr->getSubExpr();
  if (expr->getType()->isFunctionPointerType()) {
    StrCat("std::mem::transmute::<*mut ::libc::c_void", token::kComma);
    Convert(expr->getType());
    StrCat('>');
    PushParen paren(*this);
    {
      PushExprKind push(*this, ExprKind::RValue);
      Convert(va_list_expr);
    }
    EmitFresh(".arg::<*mut ::libc::c_void>()");
    return false;
  }
  Convert(va_list_expr);
  StrCat(".arg::<");
  Convert(expr->getType());
  EmitFresh(">()");
  return false;
}

bool Converter::VisitGNUNullExpr(clang::GNUNullExpr *expr) {
  // It is an integer unless it is converted to a pointer.
  EmitFresh(std::format("0_{}", GetUnboxedTypeAsString(expr->getType())));
  return false;
}

bool Converter::VisitCXXNewExpr(clang::CXXNewExpr *expr) {
  auto pointee = std::exchange(new_pointee_, std::nullopt);
  if (ConvertOwnNew(expr) || ConvertNewOfList(expr) ||
      ConvertNewInStorage(expr)) {
    return false;
  }
  if (expr->isArray()) {
    // delete[] needs the number of elements to destroy.
    bool destroyed = TypeNeedsDestruction(expr->getAllocatedType());
    if (destroyed) {
      StrCat("libcc2rs::leak_array(");
    }
    if (auto *init = llvm::dyn_cast_or_null<clang::InitListExpr>(
            GetNewInitializer(ctx_, expr))) {
      StrCat(std::format("Box::leak(Box::new({}))", ConvertFreshRValue(init)));
    } else if (auto *construct = GetArrayNewElementConstruct(ctx_, expr);
               construct &&
               IsUserDefinedDecl(construct->getConstructor()->getParent())) {
      PushBrace block(*this);
      auto record_name =
          GetRecordName(construct->getConstructor()->getParent());
      StrCat(std::format(
          "let __n = ({0}) as usize; let __p: &mut [{1}] = "
          "Box::leak((0..__n).map(|_| <{1}>::zero_init()).collect::<Box<[{1}]>>"
          "());",
          ToString(*expr->getArraySize()), record_name));
      bool guarded =
          EmitElementsGuard(ctx_.getBaseElementType(expr->getAllocatedType()),
                            "__p.as_mut_ptr()");
      StrCat("for __i in 0..__n");
      {
        PushBrace loop(*this);
        ConstructInPlace(construct, "&raw mut __p[__i]");
        if (guarded) {
          StrCat("_elements.constructed();");
        }
      }
      StrCat("__p");
    } else {
      assert(expr->getArraySize().has_value());
      auto array_size_as_string = ToString(*expr->getArraySize());
      auto alloc_type_as_string = ToString(expr->getAllocatedType());
      auto default_alloc_type_as_string =
          GetDefaultAsString(expr->getAllocatedType());
      auto type = expr->getAllocatedType();
      bool is_large =
          ctx_.getTypeSizeInChars(type).getQuantity() >= kLargeObject &&
          IsZeroedMemory(ctx_, type);
      auto new_array_as_string =
          is_large
              ? std::format("Box::leak(Box::<[{}]>::new_zeroed_slice(({}) as "
                            "usize).assume_init())",
                            alloc_type_as_string, array_size_as_string)
              : std::format(
                    "Box::leak((0..{}).map(|_| {}).collect::<Box<[{}]>>())",
                    array_size_as_string, default_alloc_type_as_string,
                    alloc_type_as_string);
      StrCat(new_array_as_string);
    }
    StrCat(destroyed ? ")" : ".as_mut_ptr()");
  } else if (pointee) {
    StrCat(
        std::format("(Box::leak(Box::new({})) as {})",
                    expr->getInitializer()
                        ? ConvertScalarCast(ToString(expr->getInitializer()),
                                            expr->getAllocatedType(), *pointee)
                        : GetDefaultAsString(*pointee),
                    ToString(ctx_.getPointerType(*pointee))));
  } else {
    // A large object can't be made on the stack, and then moved to the heap.
    auto *trivial = clang::dyn_cast_or_null<clang::CXXConstructExpr>(
        expr->getInitializer());
    if (EmitsReprCForRecords() &&
        ctx_.getTypeSizeInChars(expr->getAllocatedType()).getQuantity() >=
            kLargeObject &&
        (!expr->getInitializer() ||
         (trivial && trivial->getConstructor()->isTrivial() &&
          trivial->getNumArgs() == 0))) {
      EmitFresh(std::format("(Box::into_raw(Box::<{}>::new_zeroed()) as {})",
                            GetUnboxedTypeAsString(expr->getAllocatedType()),
                            ToString(expr->getType())));
      return false;
    }
    std::optional<clang::QualType> scalar;
    if (expr->getAllocatedType()->isScalarType()) {
      scalar = expr->getAllocatedType();
    }
    auto initializer_as_string =
        expr->getInitializer() ? ToString(expr->getInitializer(), scalar)
                               : GetDefaultAsString(expr->getAllocatedType());
    // The value of a default string has no type of its own.
    auto *construct = clang::dyn_cast_or_null<clang::CXXConstructExpr>(
        expr->getInitializer());
    auto box =
        construct && construct->getNumArgs() == 0
            ? std::format("Box::<{}>",
                          GetUnboxedTypeAsString(expr->getAllocatedType()))
            : std::string("Box");
    auto new_as_string =
        std::format("(Box::leak({}::new({})) as {})", box,
                    initializer_as_string, ToString(expr->getType()));
    StrCat(new_as_string);
  }
  MarkFresh();
  return false;
}

bool Converter::CopiesBorrowedObject(const clang::Expr *init) const {
  auto *copy = clang::dyn_cast<clang::CXXConstructExpr>(init->IgnoreImplicit());
  return BorrowsPlaces() && copy &&
         copy->getConstructor()->isCopyConstructor() &&
         !copy->getConstructor()->isTrivial();
}

bool Converter::ConvertNewInStorage(clang::CXXNewExpr *expr) {
  auto *init = expr->getInitializer();
  if (!IsPlacementNew(expr) &&
      (expr->isArray() || !init || !BuildsInStorage(init))) {
    return false;
  }
  ENSURE(!expr->isArray());
  PushBrace block(*this);
  StrCat(CreateNewStorage(expr));
  if (init) {
    ScopedValue borrows(gives_back_borrows_,
                        IsPlacementNew(expr) && CopiesBorrowedObject(init));
    ConvertInFullExpression([&] {
      BuildOrWriteIntoStorage(expr->getAllocatedType().getUnqualifiedType(),
                              init, GetReturnSlotReceiver("__p"));
    });
    StrCat(token::kSemiColon);
  }
  StrCat("__p");
  MarkFresh();
  return true;
}

std::string Converter::CreateNewStorage(clang::CXXNewExpr *expr) {
  auto allocated = expr->getAllocatedType();
  auto type = GetUnboxedTypeAsString(allocated.getUnqualifiedType());
  std::string place;
  if (IsPlacementNew(expr)) {
    place = std::format("({}).cast()", ConvertRValue(expr->getPlacementArg(0)));
  } else if (ctx_.getTypeSizeInChars(allocated).getQuantity() >= kLargeObject &&
             IsZeroedMemory(ctx_, allocated)) {
    place = std::format("Box::into_raw(Box::<{}>::new_zeroed()).cast()", type);
  } else {
    place = std::format("Box::leak(Box::new(<{}>::zero_init()))", type);
  }
  return std::format("let __p: *mut {} = {};", type, place);
}

bool Converter::VisitCXXDeleteExpr(clang::CXXDeleteExpr *expr) {
  if (ConvertVirtualDelete(expr) || ConvertOwnDelete(expr)) {
    return false;
  }
  auto *argument = expr->getArgument();
  auto destroyed_type = expr->getDestroyedType();
  PushBrace brace(*this);
  StrCat(keyword::kLet, "__p", token::kAssign, ToString(argument),
         token::kSemiColon);
  StrCat("if !__p.is_null()");
  PushBrace not_null(*this);
  if (!TypeNeedsDestruction(destroyed_type)) {
    EmitDeallocation(expr, "__p");
    return false;
  }
  const char *mut_ptr =
      destroyed_type.isConstQualified() ? "__p.cast_mut()" : "__p";
  if (expr->isArrayForm()) {
    StrCat(std::format(
        "let __n = libcc2rs::take_array_length(__p); "
        "for __i in (0..__n).rev() {{ "
        "Destructible::destroy(ReferenceBinding::bind_lvalue({0}.add(__i))); "
        "}} ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut("
        "{0}, __n)))",
        mut_ptr));
    return false;
  }
  StrCat(std::format("Destructible::destroy(ReferenceBinding::bind_lvalue({}))",
                     mut_ptr),
         token::kSemiColon);
  EmitDeallocation(expr, "__p");
  return false;
}

std::string Converter::GetPairMemberReceiver(const std::string &pair,
                                             unsigned index) {
  return std::format("&raw mut (*{}).{}", pair, index);
}

void Converter::EmitDeallocation(clang::CXXDeleteExpr *expr,
                                 const std::string &argument_as_string) {
  if (expr->isArrayForm()) {
    auto destroyed_type = expr->getDestroyedType();
    auto type = ToString(destroyed_type);
    bool is_const = destroyed_type.isConstQualified();
    StrCat(std::format(
        R"(::std::mem::drop(Box::from_raw(
          ::std::slice::from_raw_parts{0}({1},
            libcc2rs::malloc_usable_size({1} as *mut ::libc::c_void) /
            ::std::mem::size_of::<{2}>()){3})))",
        is_const ? "" : "_mut", argument_as_string, type,
        is_const ? std::format(" as *const [{0}] as *mut [{0}]", type) : ""));
  } else {
    bool cast_mut = !IsMut(expr->getDestroyedType());
    StrCat(std::format("::std::mem::drop(Box::from_raw({}{}))",
                       argument_as_string, cast_mut ? ".cast_mut()" : ""));
  }
}

void Converter::ConvertArrayConstruct(clang::CXXConstructExpr *expr) {
  if (!BuildsInStorage(expr)) {
    ConvertArrayCXXConstructExpr(expr);
    return;
  }
  if (!ConvertInBlockStorage(expr)) {
    auto receiver = in_place_.receiver;
    ConvertArrayConstructIntoStorage(expr, expr->getType(), receiver);
  }
}

void Converter::ConvertArrayCXXConstructExpr(clang::CXXConstructExpr *expr) {
  StrCat(std::format("std::array::from_fn::<_, {}, _>",
                     GetArraySize(expr->getType())));
  PushParen paren(*this);
  StrCat("|_|");
  Convert(GetElementConstruct(expr));
}

clang::CXXConstructExpr *
Converter::GetElementConstruct(clang::CXXConstructExpr *expr) {
  return MakeConstructExpr(ctx_, ctx_.getBaseElementType(expr->getType()),
                           expr->getConstructor(),
                           llvm::ArrayRef(expr->getArgs(), expr->getNumArgs()));
}

// The effects of the arguments of a variadic constructor without parameters,
// which can't use them.
std::string Converter::ConvertUnusedArguments(clang::CXXConstructExpr *expr) {
  std::string effects;
  if (expr->getConstructor()->getNumParams() == 0) {
    for (auto *arg : expr->arguments()) {
      if (arg->HasSideEffects(ctx_)) {
        effects += std::format("let _ = {};", ConvertFreshRValue(arg));
      }
    }
  }
  return effects;
}

void Converter::ConvertCXXConstructExprArgs(clang::CXXConstructExpr *expr) {
  if (ConvertInBlockStorage(expr)) {
    return;
  }
  HoistMaterializedTempBindings hoist_temps(*this, /*as_block=*/true);
  auto ctor = expr->getConstructor();
  // Whether the object is complete, for the constructor of a base.
  auto *complete = std::exchange(base_constructor_arg_, nullptr);
  if (GetVirtualBaseFields(ctor->getParent()).empty()) {
    complete = nullptr;
  }
  ScopedValue inline_args(inline_temporaries_,
                          !IsUserDefinedDecl(ctor->getParent()));
  std::string args;
  for (unsigned i = 0; i < ctor->getNumParams(); ++i) {
    assert(i < expr->getNumArgs());
    clang::Expr *arg = expr->getArg(i);
    if (auto *default_arg = clang::dyn_cast<clang::CXXDefaultArgExpr>(arg)) {
      EnterDefaultExpr(default_arg);
      arg = default_arg->getExpr();
    }
    auto converted = ConvertArg(expr, [&] {
      auto type = ctor->getParamDecl(i)->getType();
      if (UsesReturnSlot(type)) {
        // An inherited constructor forwards its parameters.
        auto *param = arg->isLValue() ? clang::dyn_cast<clang::DeclRefExpr>(arg)
                                      : nullptr;
        StrCat(std::format("{}::bind({})", GetParameterObjectMarker(),
                           param ? GetNamedDeclAsString(param->getDecl())
                                 : CreateTemporary(arg, type).Expression()));
      } else {
        ConvertVarInit(type, arg);
      }
    });
    if (auto type = ctor->getParamDecl(i)->getType();
        IsReferenceToObject(type)) {
      converted = std::format("{}::bind({})",
                              GetReferenceMarker(type->isRValueReferenceType()),
                              converted);
    }
    args += std::format("{}{}", i ? ", " : "", converted);
  }
  std::string effects;
  if (ctor->isVariadic()) {
    auto rest = llvm::ArrayRef(expr->getArgs(), expr->getNumArgs())
                    .drop_front(ctor->getNumParams());
    if (ctor->getNumParams() == 0) {
      effects = ConvertUnusedArguments(expr);
    } else {
      args +=
          std::format("{}{}", args.empty() ? "" : ", ", ConvertArg(expr, [&] {
                        StrCat("Box::<[VaArg]>::from([");
                        EmitVariadicArgs(rest, /*into_va_arg=*/true);
                        StrCat("])");
                      }));
    }
  }
  if (in_place_.object_tail && hoist_temps.empty() && effects.empty() &&
      full_expression_temporaries_->empty()) {
    auto record_name = GetRecordName(ctor->getParent());
    if (auto name = GetCtorName(ctor); name == kConstructName) {
      in_place_.object_tail->emplace(std::format("{}({})", record_name, args));
    } else {
      in_place_.object_tail->emplace(
          std::format("{}::{}({})", record_name, name, args));
    }
    return;
  }
  auto call = std::format("{}::{}{}({}{}{}{})",
                          GetRecordName(ctor->getParent()), GetCtorName(ctor),
                          complete ? "_base" : "", in_place_.receiver,
                          complete ? std::format(", {}", complete) : "",
                          args.empty() ? "" : ", ", args);
  StrCat(effects.empty() ? call : std::format("{{ {}{} }}", effects, call));
}

void Converter::ConstructInPlace(clang::Expr *init, std::string receiver) {
  ConvertFullExpression([&] { ConvertIntoStorage(init, std::move(receiver)); });
  StrCat(token::kSemiColon);
}

void Converter::ConvertIntoStorage(clang::Expr *expr, std::string receiver,
                                   std::optional<std::string> *object_tail) {
  PushExprKind push(*this, ExprKind::Void);
  ScopedValue in_place(in_place_, {expr, std::move(receiver), object_tail});
  Convert(expr);
}

bool Converter::ForwardsStorage(const clang::Expr *expr,
                                const clang::Expr *operand) {
  if (in_place_.expr != expr) {
    return false;
  }
  in_place_.expr = operand;
  return true;
}

void Converter::ConvertConditionalIntoStorage(
    clang::ConditionalOperator *expr) {
  auto receiver = in_place_.receiver;
  ScopedValue outlive(temporaries_outlive_block_,
                      temporaries_outlive_block_ || MayReferToObject(expr));
  auto branch = [&](clang::Expr *branch_expr) {
    PushBrace brace(*this);
    BuildOrWriteIntoStorage(branch_expr->getType(), branch_expr, receiver);
    StrCat(token::kSemiColon);
  };
  StrCat(keyword::kIf);
  ConvertIfCondition(expr->getCond());
  branch(expr->getTrueExpr());
  StrCat(keyword::kElse);
  branch(expr->getFalseExpr());
}

void Converter::BuildOrWriteIntoStorage(clang::QualType type, clang::Expr *expr,
                                        std::string_view receiver) {
  if (BuildsInStorage(expr)) {
    ConvertIntoStorage(expr, std::string(receiver));
    return;
  }
  if (auto *list = self_reading_var_
                       ? GetSelfReadingList(expr, self_reading_var_)
                       : nullptr) {
    ConvertInitListIntoStorage(list, std::format("({})", receiver));
    return;
  }
  std::string value;
  {
    Buffer buf(*this);
    ConvertStoredValue(type, expr);
    value = std::move(buf).str();
  }
  if (self_reading_var_ || gives_back_borrows_) {
    // What it borrows is given back before the write.
    value = std::format("{{ {} }}", value);
  }
  StrCat(std::format("({}).write({})", receiver, value));
}

void Converter::ConvertStoredValue(clang::QualType type, clang::Expr *expr) {
  PushExprKind push(*this, ExprKind::RValue);
  ConvertVarInit(type, expr);
}

void Converter::ConvertInitListIntoStorage(const clang::InitListExpr *list,
                                           std::string_view receiver) {
  PushBrace block(*this);
  auto element = [&](clang::QualType type, const clang::Expr *init,
                     std::string_view element_receiver) {
    BuildOrWriteIntoStorage(type, const_cast<clang::Expr *>(init),
                            element_receiver);
    StrCat(token::kSemiColon);
  };
  if (auto *array_type = ctx_.getAsConstantArrayType(list->getType())) {
    auto element_type = array_type->getElementType();
    bool guarded =
        EmitElementsGuard(element_type, GetElementReceiver(receiver, "0"));
    unsigned index = 0;
    for (auto *init : list->inits()) {
      element(element_type, init,
              GetElementReceiver(receiver, std::to_string(index++)));
      if (guarded) {
        StrCat("_elements.constructed();");
      }
    }
    if (list->hasArrayFiller()) {
      ConvertElementsIntoStorage(
          receiver, index, array_type->getSize().getZExtValue(),
          [&](std::string_view element_receiver) {
            element(element_type, list->getArrayFiller(), element_receiver);
            if (guarded) {
              StrCat("_elements.constructed();");
            }
          });
    }
    return;
  }
  auto *record = list->getType()->getAsRecordDecl();
  if (auto *cxx_record = clang::dyn_cast<clang::CXXRecordDecl>(record)) {
    ENSURE(llvm::none_of(cxx_record->bases(), [](const auto &base) {
      return IsBaseWithoutState(base.getType()->getAsCXXRecordDecl());
    }));
  }
  unsigned index = 0;
  auto storages = GetPackedBitStorages(record);
  auto clear_storage = [&](const clang::FieldDecl *before) {
    for (const auto &storage : storages) {
      if (storage.before == before) {
        StrCat(std::format("({}).write([0; {}]);",
                           GetFieldReceiver(receiver, storage.name),
                           storage.size));
      }
    }
  };
  for (const auto *field : GetAllFields(record)) {
    assert(index < list->getNumInits());
    clear_storage(field);
    if (field->isBitField()) {
      std::string value;
      {
        Buffer buf(*this);
        PushExprKind push(*this, ExprKind::RValue);
        ConvertFieldInit(field,
                         const_cast<clang::Expr *>(list->getInit(index++)));
        value = std::move(buf).str();
      }
      StrCat(WriteBitFieldOf(std::string(receiver), field, value));
      continue;
    }
    auto field_receiver =
        GetFieldReceiver(receiver, GetNamedDeclAsString(field));
    if (IsEmptyBase(field)) {
      if (!list->getInit(index)->HasSideEffects(ctx_)) {
        ++index;
        continue;
      }
      field_receiver =
          GetFieldAs(field, std::format("(*{}).{}", receiver,
                                        GetNamedDeclAsString(field)));
    }
    if (auto *init = list->getInit(index++); IsDefaultInitWithThis(init)) {
      PushBrace this_block(*this);
      ScopedValue in_default_init(in_default_init_, true);
      ScopedValue<clang::FunctionDecl *> no_function(curr_function_, nullptr);
      StrCat(std::format("let (__field, this) = ({}, {});", field_receiver,
                         receiver));
      element(field->getType(), init,
              CloneCapture("__field").empty() ? "__field" : "__field.clone()");
    } else {
      element(field->getType(), init, field_receiver);
    }
    if (CatchesExceptions() && TypeNeedsDestruction(field->getType())) {
      StrCat(std::format(
          "let _unwind = ::libcc2rs::UnwindGuard::new({{ let __field = {}; "
          "move || {{ {} }} }});",
          field_receiver, DestroyElement("__field", "0")));
    }
  }
  clear_storage(nullptr);
}

void Converter::ConvertArrayConstructIntoStorage(clang::CXXConstructExpr *expr,
                                                 clang::QualType type,
                                                 std::string_view receiver) {
  auto element_type = ctx_.getAsConstantArrayType(type)->getElementType();
  bool guarded = CatchesExceptions() && TypeNeedsDestruction(element_type);
  PushBrace block(*this, guarded);
  if (guarded) {
    EmitElementsGuard(element_type, GetElementReceiver(receiver, "0"));
  }
  ConvertElementsIntoStorage(
      receiver, 0, GetArraySize(type), [&](std::string_view element) {
        if (element_type->isArrayType()) {
          ConvertArrayConstructIntoStorage(expr, element_type, element);
        } else {
          ConvertIntoStorage(GetElementConstruct(expr), std::string(element));
        }
        if (guarded) {
          StrCat("; _elements.constructed()");
        }
      });
}

void Converter::ConvertElementsIntoStorage(
    std::string_view receiver, uint64_t begin, uint64_t end,
    const std::function<void(std::string_view)> &element) {
  if (begin == end) {
    return;
  }
  ScopedPush index(array_init_indices_, NewTempName());
  StrCat(
      std::format("for {} in {}..{}", array_init_indices_.back(), begin, end));
  PushBrace body(*this);
  element(GetElementReceiver(receiver, array_init_indices_.back()));
  StrCat(token::kSemiColon);
}

bool Converter::ConvertInBlockStorage(clang::Expr *producer) {
  if (!BuildsInStorage(producer)) {
    ReportUnsupported(llvm::Twine("no translation rule to construct '") +
                      producer->getType().getUnqualifiedType().getAsString() +
                      "'");
  }
  if (in_place_.expr == producer) {
    return false;
  }
  PushBrace block(*this);
  StrCat(CreatePlacementStorage(producer->getType()));
  ConvertIntoStorage(producer, GetPlacementReceiver());
  StrCat(token::kSemiColon);
  if (!isVoid()) {
    StrCat(TakePlacementValue(producer->getType()));
  }
  MarkFresh();
  return true;
}

bool Converter::ConstructsVarInPlace(clang::VarDecl *decl) {
  return decl->isLocalVarDecl() && !decl->isStaticLocal() &&
         !IsGlobalVar(decl) && decl->hasInit() &&
         CanConstructVarInPlace(decl) && BuildsInStorage(decl->getInit());
}

void Converter::EmitLocalObject(clang::VarDecl *decl) {
  auto name = GetNamedDeclAsString(decl);
  if (decl->getType()->isArrayType()) {
    if (auto alignment = GetStorageAlignment(decl)) {
      StrCat(
          std::format("let mut {}: libcc2rs::Aligned<{}, libcc2rs::Align{}> = "
                      "libcc2rs::Aligned::new({});",
                      name, PlacementStorageType(decl->getType()), *alignment,
                      PlacementStorageValue(decl->getType())));
    } else {
      StrCat(CreatePlacementStorage(decl->getType(), name));
    }
    ConstructInPlace(decl->getInit(), GetPlacementReceiver(GetVarPlace(decl)));
    EmitScopedDestructor(decl);
    return;
  }
  bool borrowed = RuleRegistry::IsBorrowed(decl);
  // An initializer that refers to the variable needs it under its own name.
  auto receiver = !borrowed && ReferencesVar(decl->getInit(), decl)
                      ? std::string("__object")
                      : name;
  std::optional<std::string> tail;
  std::string declarations;
  std::string init;
  {
    Buffer buf(*this);
    ScopedValue scope(full_expression_temporaries_, &declarations);
    ConvertIntoStorage(decl->getInit(),
                       borrowed ? name : GetStorageReceiver(receiver), &tail);
    init = std::move(buf).str();
  }
  if (!tail) {
    tail = std::format(
        "({}), |{}| {}",
        GetUnboxedTypeAsString(decl->getInit()->getType().getUnqualifiedType()),
        receiver,
        declarations.empty() ? init
                             : std::format("{{ {}{} }}", declarations, init));
  }
  StrCat(
      std::format("object!({}{}, {});", borrowed ? "mut " : "", name, *tail));
}

std::string Converter::GetStorageReceiver(std::string_view name) const {
  return std::string(name);
}

std::string Converter::ConvertObjectOperand(clang::Expr *expr, bool is_arrow) {
  Buffer buf(*this);
  PushExprKind push(*this, ExprKind::LValue);
  if (is_arrow) {
    ConvertArrow(expr);
  } else {
    Convert(expr);
  }
  return std::move(buf).str();
}

const char *Converter::GetConstructorSelf() const { return "this: *mut Self"; }

std::string Converter::CreatePlacementStorage(clang::QualType type,
                                              std::string_view name) {
  return std::format("let mut {}: {} = {};", name, PlacementStorageType(type),
                     PlacementStorageValue(type));
}

std::string Converter::PlacementStorageType(clang::QualType type) {
  return GetUnboxedTypeAsString(type.getUnqualifiedType());
}

std::string Converter::PlacementStorageValue(clang::QualType) {
  return "ZeroInitialization::zero_init()";
}

std::string Converter::GetPlacementReceiver(std::string_view name) const {
  return std::format("&raw mut {}", name);
}

std::string Converter::GetFieldPlacementReceiver(std::string_view field) const {
  return GetFieldReceiver("this", field);
}

std::string Converter::GetFieldReceiver(std::string_view receiver,
                                        std::string_view field) const {
  return std::format("&raw mut (*{}).{}", receiver, field);
}

std::string Converter::GetElementReceiver(std::string_view receiver,
                                          std::string_view index) const {
  return std::format("&raw mut (*{})[{}]", receiver, index);
}

const char *Converter::GetDelegatingReceiver() const { return "this"; }

bool Converter::CanConstructVarInPlace(const clang::VarDecl *decl) const {
  return true;
}

std::string Converter::TakePlacementValue(clang::QualType) { return "__v"; }

std::string Converter::GetReturnSlotReceiver(std::string_view slot) const {
  return std::string(slot);
}

std::string Converter::GetReturnSlotArg(std::string_view receiver) const {
  return std::string(receiver);
}

std::string Converter::GetReturnSlotParam(clang::QualType type) {
  return std::format("__return: {},",
                     ToString(ctx_.getPointerType(type.getUnqualifiedType())));
}

// Whether the object that a constructor copies is a temporary with a
// destructor, which the end of the full-expression calls.
bool Converter::OutlivesCopy(clang::Expr *source) {
  return IsTemporaryObject(ctx_, source) &&
         GetUserDefinedDestructor(source->getType()->getAsCXXRecordDecl()) &&
         (full_expression_temporaries_ || initializer_temporaries_);
}

bool Converter::VisitCXXConstructExpr(clang::CXXConstructExpr *expr) {
  if (expr->isElidable()) {
    auto *source = expr->getArg(0)->IgnoreImplicit();
    Convert(ForwardsStorage(expr, source) ? source : expr->getArg(0));
    return false;
  }

  if (RuleRegistry::ReturnsInSlot(ctx_, expr) && ConvertInBlockStorage(expr)) {
    return false;
  }

  // The rule constructs an element.
  if (expr->getType()->isArrayType() && RuleRegistry::GetExprRule(ctx_, expr)) {
    EmitFresh(GetDefaultAsString(expr->getType()));
    return false;
  }

  auto *ctor = expr->getConstructor();
  bool trivial_move = ctor->isMoveConstructor() && ctor->isTrivial() &&
                      !RuleRegistry::ReturnsInSlot(ctx_, expr);
  if (auto str = trivial_move ? std::string()
                              : GetMappedAsString(expr, expr->getArgs(),
                                                  expr->getNumArgs());
      !str.empty()) {
    StrCat(str);
    if (!IsPassThroughRule(expr)) {
      MarkFresh();
    }
    return false;
  }

  if (IsLambdaCopyOrMoveConstructor(ctor)) {
    Convert(expr->getArg(0));
    EmitFresh(std::format(".{}()", GetCopyOrMoveName(ctor)));
    return false;
  }

  // A library type copies the objects it holds with their copy constructors.
  if (IsPassThroughConstructor(ctor) && ctor->isCopyConstructor() &&
      HasUserCopyConstructor(ctor->getParent())) {
    EmitFresh(ConvertCopyThroughPointer(ConvertPointer(expr->getArg(0))));
    return false;
  }

  if (IsPassThroughConstructor(ctor) && OutlivesCopy(expr->getArg(0))) {
    EmitFresh(ConvertCloneThroughPointer(ConvertPointer(expr->getArg(0))));
    return false;
  }

  if (IsPassThroughConstructor(ctor)) {
    Convert(expr->getArg(0));
    if ((ctor->isCopyConstructor() || IsDefaultedMoveConstructor(ctor) ||
         trivial_move) &&
        !TypeIsCopyable(expr->getType())) {
      EmitFresh(".clone()");
    }
    return false;
  }

  if ((ctor->isDefaultConstructor() &&
       !(ctor->isUserProvided() && IsUserDefinedDecl(ctor)) &&
       !IsConvertibleDefaultConstructor(ctor)) ||
      (ConstructsDefaultValue(ctor) && in_place_.expr != expr)) {
    auto effects = ConvertUnusedArguments(expr);
    auto value = GetDefaultAsString(expr->getType());
    EmitFresh(effects.empty() ? value
                              : std::format("{{ {}{} }}", effects, value));
    return false;
  }

  if (expr->getType()->isArrayType()) {
    ConvertArrayConstruct(expr);
  } else {
    ConvertCXXConstructExprArgs(expr);
  }
  MarkFresh();
  return false;
}

bool Converter::VisitUnaryExprOrTypeTraitExpr(
    clang::UnaryExprOrTypeTraitExpr *expr) {
  // An extension of GNU C, where the size of void and of functions is 1.
  if (auto type = expr->getTypeOfArgument();
      type->isVoidType() || type->isFunctionType()) {
    EmitFresh("1_usize");
    return false;
  }
  const char *fn = nullptr;
  switch (expr->getKind()) {
  case clang::UnaryExprOrTypeTrait::UETT_SizeOf:
    fn = "size_of";
    break;
  case clang::UnaryExprOrTypeTrait::UETT_AlignOf:
  case clang::UnaryExprOrTypeTrait::UETT_PreferredAlignOf:
    fn = "align_of";
    break;
  default:
    // FIXME: improve error handling
    log() << "unsupported unary expr or type trait expr\n";
    return false;
  }
  if (auto type = expr->getTypeOfArgument().getNonReferenceType();
      expr->getKind() != clang::UnaryExprOrTypeTrait::UETT_SizeOf &&
      !type->isIncompleteType() &&
      ctx_.getTypeAlign(type) != GetRustAlignment(ctx_, type)) {
    EmitFresh(std::format("{}_usize", ctx_.getTypeAlign(type) / 8));
    return false;
  }
  EmitFresh(std::format("::std::mem::{}::<{}>()", fn,
                        GetUnsafeTypeAsString(expr->getTypeOfArgument())));
  return false;
}

bool Converter::VisitConceptSpecializationExpr(
    clang::ConceptSpecializationExpr *expr) {
  assert(!expr->isValueDependent());
  EmitBoolLiteral(expr->isSatisfied());
  return false;
}

bool Converter::VisitRequiresExpr(clang::RequiresExpr *expr) {
  assert(!expr->isValueDependent());
  EmitBoolLiteral(expr->isSatisfied());
  return false;
}

void Converter::EmitEvaluatedInt(clang::Expr *expr) {
  clang::Expr::EvalResult result;
  ENSURE(expr->EvaluateAsInt(result, ctx_));
  EmitFresh(std::to_string(result.Val.getInt().getExtValue()));
}

void Converter::EmitBitCast(clang::Expr *value, clang::QualType type) {
  // A cast from the lvalue, which would read it in the type of the result.
  while (auto *cast = clang::dyn_cast<clang::ImplicitCastExpr>(value)) {
    if (cast->getCastKind() != clang::CK_LValueToRValueBitCast) {
      break;
    }
    value = cast->getSubExpr();
  }
  auto from = value->getType().getUnqualifiedType();
  auto to = type.getUnqualifiedType();
  if (ctx_.hasSameType(from, to)) {
    EmitFresh(ConvertFreshRValue(value));
    return;
  }
  EmitFresh(ConvertBitCast(ConvertFreshRValue(value), from, to));
}

std::string Converter::ConvertBitCast(const std::string &value,
                                      clang::QualType from,
                                      clang::QualType to) {
  return std::format("::std::mem::transmute_copy::<{}, {}>(&{{ {} }})",
                     GetUnboxedTypeAsString(from), GetUnboxedTypeAsString(to),
                     value);
}

bool Converter::VisitTypeTraitExpr(clang::TypeTraitExpr *expr) {
  clang::Expr::EvalResult result;
  if (expr->getType()->isBooleanType() && expr->EvaluateAsInt(result, ctx_)) {
    EmitBoolLiteral(result.Val.getInt().getBoolValue());
    return false;
  }
  EmitEvaluatedInt(expr);
  return false;
}

bool Converter::VisitArrayTypeTraitExpr(clang::ArrayTypeTraitExpr *expr) {
  EmitEvaluatedInt(expr);
  return false;
}

bool Converter::VisitExpressionTraitExpr(clang::ExpressionTraitExpr *expr) {
  EmitBoolLiteral(expr->getValue());
  return false;
}

bool Converter::VisitSizeOfPackExpr(clang::SizeOfPackExpr *expr) {
  EmitEvaluatedInt(expr);
  return false;
}

std::string Converter::ConvertOffsetIndex(clang::Expr *index) {
  clang::Expr::EvalResult result;
  return index->EvaluateAsInt(result, ctx_)
             ? std::format("{}_usize", result.Val.getInt().getZExtValue())
             : std::format("({}) as usize", ConvertFreshRValue(index));
}

bool Converter::VisitOffsetOfExpr(clang::OffsetOfExpr *expr) {
  // Nothing else uses a struct that is defined here, so it isn't translated.
  auto *record = expr->getTypeSourceInfo()->getType()->getAsRecordDecl();
  const auto &src_mgr = ctx_.getSourceManager();
  if (clang::Expr::EvalResult result;
      record &&
      src_mgr.getExpansionRange(expr->getSourceRange())
          .getAsRange()
          .fullyContains(src_mgr.getExpansionLoc(record->getLocation())) &&
      expr->EvaluateAsInt(result, ctx_)) {
    EmitFresh(std::format("{}_usize", result.Val.getInt().getZExtValue()));
    return false;
  }
  // offset_of! has no indices, so each is an offset in the type of the array
  // that is added.
  std::string offset;
  auto add = [&](const std::string &term) {
    offset += (offset.empty() ? "" : " + ") + term;
  };
  auto type = expr->getTypeSourceInfo()->getType();
  std::string member_path;
  auto add_members = [&](clang::QualType root) {
    if (!member_path.empty()) {
      add(std::format("::std::mem::offset_of!({}, {})",
                      GetUnsafeTypeAsString(root), member_path));
      member_path.clear();
    }
  };
  auto add_member = [&](clang::FieldDecl *field) {
    member_path +=
        (member_path.empty() ? "" : ".") + GetNamedDeclAsString(field);
  };
  auto root = type;
  for (unsigned i = 0; i < expr->getNumComponents(); ++i) {
    const clang::OffsetOfNode &node = expr->getComponent(i);
    if (node.getKind() == clang::OffsetOfNode::Array) {
      add_members(root);
      type = ctx_.getAsArrayType(type)->getElementType();
      root = type;
      add(std::format(
          "{} * ::std::mem::size_of::<{}>()",
          ConvertOffsetIndex(expr->getIndexExpr(node.getArrayExprIndex())),
          GetUnsafeTypeAsString(type)));
    } else if (node.getKind() == clang::OffsetOfNode::Base) {
      auto base = node.getBase()->getType();
      // One without data has no field.
      if (auto *field =
              GetBaseField(type->getAsCXXRecordDecl(), node.getBase())) {
        add_member(field);
      }
      type = base;
    } else {
      ENSURE(node.getKind() == clang::OffsetOfNode::Field);
      add_member(node.getField());
      type = node.getField()->getType();
    }
  }
  add_members(root);
  EmitFresh(offset.contains(" ") ? std::format("({})", offset) : offset);
  return false;
}

bool Converter::VisitEnumDecl(clang::EnumDecl *decl) {
  // A declaration before the enumerators, which C has as an extension.
  if (decl->getIntegerType().isNull()) {
    return false;
  }
  // Other files may define the same type.
  if (!decl_ids_.insert(GetID(decl)).second) {
    return false;
  }
  if (Mapper::Contains(ctx_, ctx_.getCanonicalTagType(decl))) {
    return false;
  }
  auto name = GetRecordName(decl);
  StrCat(std::format("pub type {} = {};", name,
                     GetUnsafeTypeAsString(decl->getIntegerType())));
  bool is_bool = decl->getIntegerType()->isBooleanType();
  for (auto e : decl->enumerators()) {
    llvm::SmallVector<char, 32> init;
    e->getInitVal().toString(init, 10);
    std::string value(init.data(), init.size());
    if (is_bool) {
      value = e->getInitVal().getBoolValue() ? "true" : "false";
    }
    StrCat(
        std::format("pub const {}: {} = {};", EnumeratorName(e), name, value));
  }
  return false;
}

std::string
Converter::EnumeratorName(const clang::EnumConstantDecl *decl) const {
  auto *enum_decl = clang::cast<clang::EnumDecl>(decl->getDeclContext());
  return std::format("{}_{}", GetRecordName(enum_decl),
                     std::string_view(decl->getName()));
}

bool Converter::VisitCXXDefaultArgExpr(clang::CXXDefaultArgExpr *expr) {
  EnterDefaultExpr(expr);
  Convert(expr->getExpr());
  return false;
}

bool Converter::VisitConstantExpr(clang::ConstantExpr *expr) {
  ScopedValue constant(constant_evaluated_,
                       constant_evaluated_ || expr->isImmediateInvocation());
  Convert(expr->getSubExpr());
  MarkFresh();
  return false;
}

bool Converter::VisitLambdaExpr(clang::LambdaExpr *expr) {
  auto decl = expr->getLambdaClass();
  if (decl->captures().empty() && !decl->isGenericLambda()) {
    ConvertCapturelessLambda(decl);
    return false;
  }
  StrCat("lambda!");
  PushParen paren(*this);
  if (decl->isGenericLambda()) {
    StrCat("Generic", token::kComma);
  }
  {
    PushBrace captures(*this);
    auto init = expr->capture_init_begin();
    for (auto field : decl->fields()) {
      auto *capture = *init++;
      if (CatchesExceptions() && TypeNeedsDestruction(field->getType()) &&
          std::any_of(init, expr->capture_init_end(),
                      [&](const clang::Expr *later) {
                        return sema_->canThrow(later) != clang::CT_Cannot;
                      })) {
        StrCat("#[guarded]");
      }
      ConvertLambdaCapture(field, capture);
    }
  }
  ForEachLambdaCallOperator(decl, [&](clang::CXXMethodDecl *call_operator) {
    StrCat(token::kComma);
    ConvertLambdaClosure(decl, call_operator);
  });
  MarkFresh();
  return false;
}

void Converter::ConvertCapturelessLambda(const clang::CXXRecordDecl *decl,
                                         clang::CXXMethodDecl *call_operator) {
  if (decl->isGenericLambda() && !call_operator) {
    StrCat("lambda!");
    PushParen paren(*this);
    StrCat("Generic", token::kComma, "{}");
    ForEachLambdaCallOperator(decl, [&](clang::CXXMethodDecl *call_operator) {
      StrCat(token::kComma);
      ConvertLambdaClosure(decl, call_operator);
    });
    MarkFresh();
    return;
  }
  if (!call_operator) {
    call_operator = decl->getLambdaCallOperator();
  }
  auto proto = call_operator->getType()->castAs<clang::FunctionProtoType>();
  StrCat(std::format("FnPtr::<{}>::new", ConvertFunctionPointerType(proto)));
  PushParen paren(*this);
  ConvertLambdaClosure(decl, call_operator);
  MarkFresh();
}

void Converter::ConvertLambdaCapture(const clang::FieldDecl *field,
                                     clang::Expr *init) {
  auto type = field->getType();
  std::string dims;
  for (; type->isArrayType();
       type = ctx_.getAsArrayType(type)->getElementType()) {
    dims += std::format(", {}", GetArraySize(type));
  }
  if (auto *record = type->getAsCXXRecordDecl();
      record && IsUserDefinedDecl(record) && !record->isLambda()) {
    for (bool is_move : {false, true}) {
      // A constant is copied when the closure is moved.
      if (is_move && type.isConstQualified()) {
        continue;
      }
      if (auto *ctor = GetConvertedCopyOrMoveConstructor(record, is_move);
          ctor && ctor->isMoveConstructor() == is_move) {
        StrCat(std::format("#[{}({}::{}{})]",
                           is_move ? "move_constructor" : "copy_constructor",
                           GetRecordName(record), GetCtorName(ctor), dims));
      }
    }
  }
  StrCat(keyword::kLet, GetNamedDeclAsString(field), token::kColon);
  Convert(field->getType());
  StrCat(token::kAssign);
  ConvertVarInit(field->getType(), init);
  StrCat(token::kSemiColon);
}

void Converter::ConvertLambdaClosure(const clang::CXXRecordDecl *decl,
                                     clang::CXXMethodDecl *call_operator) {
  StrCat('|');
  if (UsesReturnSlot(call_operator->getReturnType())) {
    StrCat(GetReturnSlotParam(call_operator->getReturnType()));
  }
  ConvertParamList(call_operator->parameters(), call_operator->isVariadic());
  StrCat('|');
  ConvertFunctionReturnType(call_operator);
  PushBrace body(*this);
  std::optional<PushBrace> unsafe_brace;
  if (decl->captures().empty() && !decl->isGenericLambda()) {
    StrCat(keyword_unsafe_);
    unsafe_brace.emplace(*this);
  }
  EmitFunctionPreamble(call_operator);
  ScopedValue push_fn(curr_function_, call_operator);
  ScopedValue function_body(in_const_initializer_, false);
  ScopedValue runtime_body(constant_evaluated_, false);
  ConvertFunctionBody(curr_function_);
}

bool Converter::VisitImplicitValueInitExpr(clang::ImplicitValueInitExpr *expr) {
  if (auto *arr_ty = ctx_.getAsConstantArrayType(expr->getType())) {
    auto elem_ty = arr_ty->getElementType();
    if (elem_ty->isIntegerType() && !elem_ty->isEnumeralType()) {
      StrCat(std::format("[0; {}]", arr_ty->getSize().getZExtValue()));
    } else if (elem_ty->isMemberPointerType()) {
      StrCat(std::format("[{}; {}]", GetDefaultAsString(elem_ty),
                         arr_ty->getSize().getZExtValue()));
    } else if (elem_ty->isRecordType()) {
      StrCat(std::format("std::array::from_fn::<_, {}, _>(|_| {})",
                         arr_ty->getSize().getZExtValue(),
                         GetDefaultAsString(elem_ty)));
    } else {
      StrCat(
          std::format("std::array::from_fn::<_, {}, _>(|_| Default::default())",
                      arr_ty->getSize().getZExtValue()));
    }
    MarkFresh();
    return false;
  }

  EmitFresh(GetDefaultAsString(expr->getType()));
  return false;
}

bool Converter::VisitCXXScalarValueInitExpr(
    clang::CXXScalarValueInitExpr *expr) {
  EmitFresh(GetDefaultAsString(expr->getType()));
  return false;
}

void Converter::ConvertCaseTest(clang::CaseStmt *stmt) {
  // GNU C has ranges.
  auto *last = stmt->getRHS();
  StrCat(last ? "__v >= " : "__v == ");
  Convert(stmt->getLHS());
  if (last) {
    StrCat("&& __v <= ");
    Convert(last);
  }
}

bool Converter::ConvertSwitchCaseCondition(clang::SwitchCase *stmt) {
  clang::Stmt *cur = stmt;
  clang::SwitchCase *last = nullptr;
  bool first = true;

  while (auto *sc = clang::dyn_cast<clang::SwitchCase>(cur)) {
    if (auto *case_stmt = clang::dyn_cast<clang::CaseStmt>(sc)) {
      if (!first) {
        StrCat("||");
      }
      ConvertCaseTest(case_stmt);
    }
    last = sc;
    first = false;
    cur = sc->getSubStmt();
  }

  if (clang::isa<clang::CaseStmt>(last)) {
    StrCat(" => ");
  } else /* DefaultStmt */ {
    StrCat("_ => ");
  }
  return false;
}

void Converter::EmitSwitchArm(const SwitchArm &arm, bool is_default) {
  if (is_default) {
    StrCat("_ => ");
  } else {
    StrCat("__v if ");
    ConvertSwitchCaseCondition(arm.head);
  }
  if (!arm.label.empty()) {
    StrCat(std::format("'{}: ", arm.label.str()));
  }
  StrCat(token::kOpenCurlyBracket);
  if (arm.cold) {
    StrCat("std::hint::cold_path();");
  }
  for (auto *t : arm.body) {
    Convert(t);
  }
  StrCat("},");
}

bool Converter::VisitSwitchStmt(clang::SwitchStmt *stmt) {
  if (IsFlattened(stmt)) {
    ConvertGotoBlock(stmt);
    return false;
  }
  auto *body = clang::cast<clang::CompoundStmt>(stmt->getBody());
  auto arms = AnalyzeSwitchArms(body);

  bool needs_switch_macro = std::ranges::any_of(arms, [](const SwitchArm &arm) {
    return !arm.label.empty() || arm.has_fallthrough;
  });

  ScopedValue break_switch(break_label_, needs_switch_macro ? "" : "'switch");
  ScopedValue break_try(break_try_, nullptr);
  ScopedValue break_goto(break_goto_, "");

  // The variables of the init statement and of the condition are only
  // visible in the switch.
  auto *cond_var = stmt->getConditionVariableDeclStmt();
  PushBrace scope(*this, stmt->getInit() || cond_var);
  Convert(stmt->getInit());
  Convert(cond_var);

  if (needs_switch_macro) {
    StrCat("switch!");
  } else {
    StrCat("'switch:");
  }

  PushParen switch_macro_paren(*this, needs_switch_macro);
  PushBrace switch_label_brace(*this, !needs_switch_macro);

  if (needs_switch_macro) {
    StrCat("match", ConvertRValue(stmt->getCond()));
  } else {
    StrCat(std::format("match {{ {} }}", ConvertRValue(stmt->getCond())));
  }

  PushBrace match_brace(*this);

  // switch! keeps source order for fallthrough and reorders only dispatch.
  const SwitchArm *default_arm = nullptr;
  for (const auto &arm : arms) {
    if (arm.is_default_case) {
      default_arm = &arm;
      if (!needs_switch_macro) {
        continue;
      }
    }
    EmitSwitchArm(arm, arm.is_default_case);
  }

  if (default_arm) {
    if (!needs_switch_macro) {
      EmitSwitchArm(*default_arm, /*is_default=*/true);
    }
  } else {
    StrCat(R"( _ => {})");
  }

  return false;
}

// TODO: right now defaults go into the constructor, but they should also be
// placed in the Default trait impl.
bool Converter::VisitCXXDefaultInitExpr(clang::CXXDefaultInitExpr *expr) {
  EnterDefaultExpr(expr);
  ForwardsStorage(expr, expr->getExpr());
  if (expr->isPRValue() && expr->getType()->isScalarType()) {
    Convert(expr->getExpr(), expr->getType());
  } else {
    Convert(expr->getExpr());
  }
  return false;
}

bool Converter::VisitPredefinedExpr(clang::PredefinedExpr *expr) {
  Convert(expr->getFunctionName());
  return false;
}

bool Converter::TraverseClassTemplateSpecializationDecl(
    clang::ClassTemplateSpecializationDecl *decl) {
  if (decl->isExplicitSpecialization() && IsUserDefinedDecl(decl) &&
      !IsUserDefinedDecl(decl->getSpecializedTemplate())) {
    VisitCXXRecordDecl(decl);
  }
  return true;
}

bool Converter::VisitClassTemplateDecl(clang::ClassTemplateDecl *decl) {
  auto &src_mgr = ctx_.getSourceManager();
  // Others may be instantiated while they are converted.
  llvm::SmallVector<clang::ClassTemplateSpecializationDecl *> specs(
      decl->specializations());
  for (auto *decl : specs) {
    if (IsLibraryOnlySpecialization(decl) || IsUnusedLibraryDecl(decl)) {
      continue;
    }
    // A library header may specialize a template of the program, or of the
    // library classes that are translated.
    if (decl->isExplicitSpecialization() &&
        src_mgr.isInSystemHeader(decl->getLocation())) {
      continue;
    }
    VisitCXXRecordDecl(decl);
  }
  return false;
}

bool Converter::VisitCXXStdInitializerListExpr(
    clang::CXXStdInitializerListExpr *expr) {
  auto *backing = expr->getSubExpr();
  auto str = GetMappedAsString(expr, &backing, 1);
  ENSURE(!str.empty());
  EmitFresh(str);
  return false;
}

std::string Converter::GetArrayDefaultAsString(clang::QualType qual_type) {
  if (auto *array_type = ctx_.getAsConstantArrayType(qual_type)) {
    auto size_as_string = GetNumAsString(array_type->getSize());
    auto element_type = array_type->getElementType();
    auto element_type_as_string = GetDefaultAsString(element_type);
    auto base_type = ctx_.getBaseElementType(element_type);
    if (base_type->getAsRecordDecl() && !RecordDerivesCopy(base_type)) {
      return std::format("std::array::from_fn::<_, {}, _>(|_| {})",
                         size_as_string.c_str(), element_type_as_string);
    }
    return std::format("[{}; {}]", element_type_as_string,
                       size_as_string.c_str());
  }
  if (auto *array_type = ctx_.getAsVariableArrayType(qual_type)) {
    if (hoisting_) {
      return "Default::default()";
    }
    auto element_type = array_type->getElementType();
    return std::format("(0..{}).map(|_| {}).collect::<Box<[{}]>>()",
                       ConvertFreshRValue(array_type->getSizeExpr()),
                       GetDefaultAsString(element_type),
                       ToString(element_type));
  }
  if (ctx_.getAsIncompleteArrayType(qual_type)) {
    return "[]";
  }
  return {};
}

std::string Converter::GetDefaultAsString(clang::QualType qual_type) {
  qual_type = GetAtomicValueType(qual_type);
  if (auto lambda = AsLambdaClass(qual_type);
      lambda && lambda->captures().empty()) {
    Buffer buf(*this);
    ConvertCapturelessLambda(lambda);
    return std::move(buf).str();
  }

  if (IsVaListType(qual_type)) {
    return "::std::ptr::null()";
  }

  if (auto arr = GetArrayDefaultAsString(qual_type); !arr.empty()) {
    return arr;
  }

  if (auto init = Mapper::MapInitializer(*this, qual_type); !init.empty()) {
    return init;
  }

  if (qual_type->isNullPtrType()) {
    return GetDefaultAsString(ctx_.VoidPtrTy);
  }

  if (qual_type->isAnyComplexType() || qual_type->isVectorType()) {
    return std::format("<{}>::default()",
                       ToString(qual_type.getUnqualifiedType()));
  }

  if (qual_type->isMemberDataPointerType()) {
    return "DataMemberPointer::null()";
  }

  if (qual_type->isMemberFunctionPointerType()) {
    return "MemberFunctionPointer::null()";
  }

  if (qual_type->isPointerType()) {
    auto pointee = qual_type->getPointeeType();
    if (pointee->isFunctionType()) {
      return "None";
    }
    return pointee.isConstQualified() ? "std::ptr::null()"
                                      : "std::ptr::null_mut()";
  }

  if (auto *record = qual_type->getAsRecordDecl();
      record && IsUserDefinedDecl(record)) {
    auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(record);
    ENSURE((!cxx || !cxx->hasDefaultConstructor() ||
            HasValueDefaultConstructor(cxx)) &&
           "a default constructor that uses this constructs into storage");
    if (HasValueDefaultConstructor(record)) {
      return std::format("<{}>::default()",
                         ToString(qual_type.getUnqualifiedType()));
    }
    return std::format("{} {{ <{}>::zero_init() }}", keyword_unsafe_,
                       ToString(qual_type.getUnqualifiedType()));
  }

  return GetDefaultAsStringFallback(qual_type);
}

std::string Converter::GetDefaultAsStringFallback(clang::QualType qual_type) {
  qual_type = qual_type.getUnqualifiedType().getCanonicalType();

  if (auto record = qual_type->getAsRecordDecl()) {
    if (ctx_.getSourceManager().isInSystemHeader(record->getLocation()) &&
        qual_type.isPODType(ctx_)) {
      return std::format("unsafe {{ std::mem::zeroed::<{}>() }}",
                         ToString(qual_type));
    }
  }

  if (qual_type->isEnumeralType()) {
    return GetDefaultAsString(
        qual_type->castAs<clang::EnumType>()->getDecl()->getIntegerType());
  }

  return std::format("<{}>::default()", ToString(qual_type));
}

std::string Converter::ConvertVarDefaultInit(const clang::VarDecl *decl) {
  return GetDefaultAsString(decl->getType());
}

std::string Converter::ConvertVarZeroInit(const clang::VarDecl *decl) {
  return std::format("unsafe {{ <{}>::zero_init() }}",
                     ToString(decl->getType()));
}

std::string
Converter::GetOverloadedFunctionName(const clang::CXXMethodDecl *decl) {
  auto name = GetFunctionBaseName(decl);
  if (auto *conversion = clang::dyn_cast<clang::CXXConversionDecl>(decl)) {
    name = GetConversionName(conversion);
  }
  name += std::format("_{}", GetMethodIndex(decl));

  if (const auto *targs = decl->getTemplateSpecializationArgs()) {
    std::vector<clang::TemplateArgument> args;
    for (const auto &arg : targs->asArray()) {
      if (arg.getKind() == clang::TemplateArgument::Pack) {
        args.insert(args.end(), arg.pack_begin(), arg.pack_end());
      } else {
        args.push_back(arg);
      }
    }
    for (const auto &arg : args) {
      name += '_';
      switch (arg.getKind()) {
      case clang::TemplateArgument::Type:
        name += Printer::ToRustName(
            arg.getAsType().getCanonicalType().getAsString());
        break;
      case clang::TemplateArgument::Integral:
        name += Printer::ToRustName(
            std::string(GetNumAsString(arg.getAsIntegral())));
        break;
      default:
        name += "targ";
        break;
      }
    }
  }

  ToIdentifier(name);
  return decl->getTemplateSpecializationArgs()
             ? GetDistinctName(std::move(name), decl)
             : name;
}

std::string Converter::GetRecordName(const clang::NamedDecl *decl) const {
  auto ID = GetID(decl);
  if (auto it = inner_structs_.find(ID); it != inner_structs_.end()) {
    return it->second;
  }
  return GetDistinctName(
      Printer::ToRustName(Printer::ToString(ctx_, GetTypeForDecl(ctx_, decl))),
      decl);
}

std::string Converter::GetRecordSpelling(const clang::NamedDecl *decl) const {
  if (curr_function_ && RuleRegistry::GetEnclosingRequirement(curr_function_)) {
    auto *self = RuleRegistry::GetRequirementTypes(curr_function_)
                     .front()
                     ->getAsTagDecl();
    if (self && self->getCanonicalDecl() == decl->getCanonicalDecl()) {
      return "Self";
    }
  }
  return GetRecordName(decl);
}

std::vector<const char *>
Converter::GetStructAttributes(const clang::RecordDecl *decl) {
  if (decl->isUnion()) {
    std::vector<const char *> union_attrs = {"CppRecord"};
    if (!HasObjectInUnion(decl)) {
      union_attrs = {"Copy", "Clone", "VaArg", "CppRecord"};
    }
    AddSpecialMemberDerives(decl, union_attrs);
    return union_attrs;
  }

  std::vector<const char *> struct_attrs;

  if (RecordDerivesCopyTrait(decl)) {
    struct_attrs.emplace_back("Copy");
  }

  if ((HasDefaultedCopyConstructor(decl) && !HasUserCopyConstructor(decl)) ||
      RecordDerivesCopyTrait(decl)) {
    struct_attrs.emplace_back("Clone");
  }

  if (RecordImplementsClone(decl) && !HasUserCopyConstructor(decl)) {
    struct_attrs.emplace_back("VaArg");
  }
  struct_attrs.emplace_back("CppRecord");

  AddSpecialMemberDerives(decl, struct_attrs);

  return struct_attrs;
}

std::string Converter::GetUnsafeTypeAsString(clang::QualType qual_type) const {
  std::string type_as_string;
  Converter converter(type_as_string, ctx_);
  converter.Convert(qual_type);
  return std::string(Trim(type_as_string));
}

void Converter::ConvertVarInit(clang::QualType qual_type, clang::Expr *expr) {
  qual_type = GetAtomicValueType(qual_type);
  if (IsVolatileScalar(qual_type) && !IsConstantValue(expr)) {
    // The value is computed even if the object isn't read.
    StrCat("::std::hint::black_box");
    PushParen paren(*this);
    ConvertVarInit(qual_type.getUnqualifiedType(), expr);
    return;
  }
  // The temporaries of the initializer of a reference end after the
  // reference is made to the object, which outlives them.
  if (auto *cleanups = clang::dyn_cast<clang::ExprWithCleanups>(expr);
      cleanups && qual_type->isReferenceType()) {
    ConvertFullExpression(
        [&] { ConvertVarInit(qual_type, cleanups->getSubExpr()); });
    return;
  }
  if (qual_type->isFunctionReferenceType()) {
    PushExprKind push(*this, ExprKind::AddrOf);
    ScopedPush init_type(curr_init_type_, qual_type);
    Convert(expr, qual_type);
    return;
  }
  if (qual_type->isReferenceType() && !IsReferenceType(expr)) {
    // A reference to a temporary is a pointer to the temporary's owner.
    auto *temp = GetBoundTemporary(expr);
    if (temp && IsExtendedTemporary(temp)) {
      PushExprKind push(*this, ExprKind::AddrOf);
      Convert(temp);
      return;
    }
    if (temp) {
      StrCat(CreateTemporary(expr, qual_type).Expression());
      return;
    }
    auto *inner = expr->IgnoreParenImpCasts();
    auto *assign = clang::dyn_cast<clang::BinaryOperator>(inner);
    auto *opcall = clang::dyn_cast<clang::CXXOperatorCallExpr>(inner);
    if (inner->isLValue() &&
        (clang::isa<clang::ConditionalOperator>(inner) ||
         (assign && assign->isAssignmentOp()) ||
         (opcall && opcall->getOperator() == clang::OO_Equal &&
          !IsUserOperatorCall(opcall)))) {
      PushExprKind push(*this, ExprKind::AddrOf);
      Convert(inner);
      return;
    }
    // A reference may be to the element after the last one, as a pointer.
    if (auto *subscript = clang::dyn_cast<clang::ArraySubscriptExpr>(inner);
        subscript && expr->isLValue() &&
        subscript->getBase()
            ->IgnoreParenImpCasts()
            ->getType()
            ->isConstantArrayType() &&
        !IsInArrayBounds(ctx_, subscript)) {
      auto pointee = subscript->getType();
      if (!IsMut(qual_type)) {
        pointee.addConst();
      }
      PushExprKind push(*this, ExprKind::RValue);
      ConvertAddrOf(subscript, ctx_.getPointerType(pointee));
      return;
    }
    StrCat(token::kRef);
    if (IsMut(qual_type)) {
      StrCat(keyword_mut_);
    }
  }
  PushExprKind push(*this,
                    IsReferenceType(expr) || qual_type->isFunctionPointerType()
                        ? ExprKind::AddrOf
                    : qual_type->isReferenceType() ? ExprKind::LValue
                                                   : ExprKind::FreshRValue);
  ScopedPush init_type(curr_init_type_, qual_type);
  Convert(expr, qual_type);
}

void Converter::ConvertUnsignedArithOperand(clang::Expr *expr,
                                            clang::QualType type) {
  bool needs_cast =
      (expr->isIntegerConstantExpr(ctx_) &&
       !clang::isa<clang::ImplicitCastExpr>(expr)) ||
      Mapper::Map(*this, expr->getType()) != Mapper::Map(*this, type);
  PushParen paren(*this, needs_cast);
  Convert(expr);
  if (needs_cast) {
    ConvertCast(type);
  }
}

// A null pointer constant has no pointee, and equals any other.
void Converter::ConvertNullPtrEquality(clang::Expr *expr) {
  if (!expr->HasSideEffects(ctx_)) {
    StrCat("true");
  } else {
    PushBrace brace(*this);
    StrCat(keyword::kLet, "_: ", ToString(ctx_.VoidPtrTy), token::kAssign);
    Convert(expr);
    StrCat("; true");
  }
  MarkFresh();
}

void Converter::ConvertEqualsNullPtr(clang::Expr *expr) {
  if (expr->getType()->isNullPtrType()) {
    ConvertNullPtrEquality(expr);
    return;
  }
  StrCat('(');
  {
    ScopedValue names_type(names_null_type_, true);
    Convert(expr);
  }
  EmitFresh(expr->getType()->isFunctionPointerType() ? ").is_none()"
                                                     : ").is_null()");
}

void Converter::ConvertPointerSubscript(clang::ArraySubscriptExpr *expr) {
  bool deref = !isAddrOf();
  PushParen paren(*this, deref);
  if (deref) {
    StrCat(token::kStar);
  }
  ConvertPointerOffset(expr->getBase(), expr->getIdx());
}

void Converter::ConvertPointerOffset(clang::Expr *base, clang::Expr *idx,
                                     bool is_addition) {
  Convert(base);
  StrCat(token::kDot, "offset");
  PushParen outer(*this);
  if (!is_addition) {
    StrCat(token::kMinus);
  }
  PushParen neg_paren(*this, !is_addition);
  {
    PushParen inner(*this);
    PushExprKind push(*this, ExprKind::RValue);
    Convert(idx);
  }
  StrCat(keyword::kAs, "isize");
  MarkFresh();
}

static bool IsFlexibleArrayMemberAccess(clang::ASTContext &ctx,
                                        clang::Expr *array) {
  // The array that a pointer or a reference to one of unknown bound refers to.
  // A global variable has its bound.
  auto *ref = clang::dyn_cast<clang::DeclRefExpr>(array->IgnoreParens());
  if (array->getType()->isIncompleteArrayType() &&
      (!ref || ref->getDecl()->getType()->isReferenceType())) {
    return true;
  }
  auto is_like = [&](bool ignore_substitution) {
    return array->isFlexibleArrayMemberLike(
        ctx, clang::LangOptions::StrictFlexArraysLevelKind::OneZeroOrIncomplete,
        ignore_substitution);
  };
  if (is_like(/*ignore_substitution=*/true)) {
    return true;
  }
  auto *member = clang::dyn_cast<clang::MemberExpr>(array->IgnoreParens());
  if (!member || !is_like(/*ignore_substitution=*/false)) {
    return false;
  }
  // The size may be a macro, but not one that depends on a template argument.
  auto *field = clang::dyn_cast<clang::FieldDecl>(member->getMemberDecl());
  auto *info = field ? field->getTypeSourceInfo() : nullptr;
  auto loc =
      info ? info->getTypeLoc().IgnoreParens().getAs<clang::ArrayTypeLoc>()
           : clang::ArrayTypeLoc();
  auto *size = loc ? loc.getSizeExpr() : nullptr;
  if (auto *constant = clang::dyn_cast_or_null<clang::ConstantExpr>(size)) {
    size = constant->getSubExpr();
  }
  return size && clang::isa<clang::IntegerLiteral>(size->IgnoreParenImpCasts());
}

void Converter::EmitFlexibleArrayElementPtr(clang::Expr *array,
                                            clang::Expr *idx, bool is_mut) {
  {
    ScopedValue no_autoref(autoref_mut_, std::nullopt);
    Convert(array);
  }
  StrCat(is_mut ? ".as_mut_ptr()" : ".as_ptr()", ".add");
  {
    PushParen call(*this);
    {
      PushParen paren(*this);
      Convert(idx);
    }
    StrCat(keyword::kAs, "usize");
  }
}

void Converter::ConvertArraySubscript(clang::Expr *base, clang::Expr *idx,
                                      clang::QualType type) {
  if (auto inner = base->IgnoreImplicit()) {
    if (inner->getType()->isArrayType() &&
        IsFlexibleArrayMemberAccess(ctx_, inner)) {
      PushParen outer(*this);
      StrCat(token::kStar);
      EmitFlexibleArrayElementPtr(inner, idx,
                                  !inner->getType().isConstQualified());
      return;
    }
  }
  std::optional<PushExprKind> place;
  if (isAddrOf()) {
    StrCat(token::kRef, type.isConstQualified() ? "" : keyword_mut_);
    place.emplace(*this, ExprKind::LValue);
  }
  Convert(IgnoreCastsOfSameClass(base));
  if (base->getType()->isVectorType()) {
    StrCat(".lanes");
  }
  ScopedValue no_autoref(autoref_mut_, std::nullopt);
  PushBracket bracket(*this);
  {
    PushParen paren(*this);
    Convert(idx);
  }

  if (Mapper::Map(*this, idx->getType()) != "usize") {
    StrCat(keyword::kAs, "usize");
  }
  // The element is a place, whatever the index is.
  SetValueFreshness(type);
}

// Assigns an object of a class. If the value of the assignment is used, the
// object is only evaluated once.
void Converter::ConvertObjectAssignment(clang::Expr *lhs, clang::Expr *rhs) {
  if (isVoid() ||
      (!MayHaveSideEffects(ctx_, lhs) && !IsTemporaryObject(ctx_, lhs))) {
    ConvertAssignment(lhs, rhs, "=");
    return;
  }
  auto value = ConvertFreshRValue(rhs, lhs->getType().getUnqualifiedType());
  auto object = ConvertFreshPointer(lhs);
  auto place = *keyword_unsafe_ ? "(*__lhs)" : "__lhs";
  EmitFresh(
      std::format("{{ let __rhs = {}; let __lhs = {}; {} {} }}", value, object,
                  *keyword_unsafe_ ? std::format("{} = __rhs;", place)
                                   : std::format("{}.write(__rhs);", place),
                  isAddrOf()         ? "__lhs"
                  : *keyword_unsafe_ ? std::format("{}.clone()", place)
                                     : std::format("{}.read()", place)));
}

void Converter::ConvertAssignment(clang::Expr *lhs, clang::Expr *rhs,
                                  std::string_view assign_operator) {
  std::string lhs_as_string;
  {
    ScopedPush init_type(curr_init_type_, lhs->getType());
    lhs_as_string = ConvertLValue(lhs);
  }
  auto rhs_as_string = ConvertFreshRValue(rhs, lhs->getType());

  PushBrace brace(*this, !isVoid());

  if (IsEmptyClass(lhs->getType()->getAsCXXRecordDecl())) {
    // The byte of the object may be the one of another that it is a base of.
    StrCat("_ = (", "&raw const", lhs_as_string, ",", rhs_as_string, ")");
  } else {
    StrCat(lhs_as_string, assign_operator, rhs_as_string);
  }
  if (!isVoid()) {
    StrCat(token::kSemiColon,
           isAddrOf() ? ToString(lhs) : ConvertFreshRValue(lhs));
  }
}

void Converter::ConvertFunctionParameters(clang::FunctionDecl *decl) {
  if (UsesReturnSlot(decl->getReturnType())) {
    StrCat(GetReturnSlotParam(decl->getReturnType()));
  }
  if (clang::isa<clang::CXXConstructorDecl>(decl) && GetInitMethod(decl)) {
    ScopedValue in_formals(in_function_formals_, true);
    for (auto *param : DefinitionParameters(decl)) {
      auto name = GetNamedDeclAsString(param);
      auto type = GetConvertedVarType(param);
      bool is_mut = NeedsMut(param, type, name);
      StrCat(std::format("{}{}: {},", is_mut ? "mut " : "", name,
                         GetConstructorArgType(param)));
    }
    return;
  }
  ConvertParamList(DefinitionParameters(decl),
                   decl->isVariadic() &&
                       !(clang::isa<clang::CXXConstructorDecl>(decl) &&
                         decl->getNumParams() == 0));
}

// Whether decl is noexcept, but executes code that can throw.
bool Converter::MayThrow(clang::CXXDestructorDecl *decl) {
  if (!CatchesExceptions()) {
    return false;
  }
  auto *proto = sema_->ResolveExceptionSpec(
      decl->getLocation(), decl->getType()->castAs<clang::FunctionProtoType>());
  return proto && !proto->isNothrow();
}

bool Converter::EndsExceptions(const clang::FunctionDecl *decl) {
  auto *proto = decl->getType()->getAs<clang::FunctionProtoType>();
  return proto && !HasCheckedSpecification(decl) &&
         !clang::isUnresolvedExceptionSpec(proto->getExceptionSpecType()) &&
         proto->isNothrow() && decl->getBody() &&
         sema_->canThrow(decl->getBody()) != clang::CT_Cannot;
}

void Converter::EmitFunctionPreamble(clang::FunctionDecl *decl) {
  if (CatchesExceptions() && EndsExceptions(decl)) {
    StrCat("let _noexcept = ::libcc2rs::NoExcept::new();");
  }
  for (auto *param : DefinitionParameters(decl)) {
    if (UsesReturnSlot(param->getType())) {
      auto name = GetNamedDeclAsString(param);
      StrCat(std::format(
          "let {} = {};", name,
          GetReferredObjectPointer(name, GetConvertedVarType(param))));
    }
  }
  if (auto *method = clang::dyn_cast<clang::CXXMethodDecl>(decl);
      method && TakesReferenceReceiver(method)) {
    clang::QualType object = ctx_.getCanonicalTagType(method->getParent());
    if (!MethodNeedsMutableReceiver(method)) {
      object.addConst();
    }
    StrCat(std::format(
        "let this = {};",
        GetReferredObjectPointer("this", ctx_.getLValueReferenceType(object))));
  }
  for (auto *param : DefinitionParameters(decl)) {
    auto type = param->getType();
    if (!IsReferenceToObject(type)) {
      continue;
    }
    auto name = GetNamedDeclAsString(param);
    StrCat(std::format("let {} = {};", name,
                       GetReferredObjectPointer(name, type)));
  }
}

std::string Converter::GetReferredObjectPointer(std::string_view reference,
                                                clang::QualType type) {
  return std::format("({}.as_ptr() as {})", reference,
                     ToString(ctx_.getPointerType(type->getPointeeType())));
}

void Converter::ConvertParamList(llvm::ArrayRef<clang::ParmVarDecl *> params,
                                 bool is_variadic) {
  ScopedValue in_formals(in_function_formals_, true);
  for (auto *param : params) {
    if (IsReferenceToObject(param->getType())) {
      StrCat(std::format("{}: {},", GetNamedDeclAsString(param),
                         GetReferenceMarkerAsString(param->getType())));
      continue;
    }
    ConvertVarDeclSkipInit(param);
    StrCat(token::kComma);
  }
  if (is_variadic) {
    StrCat("__args: Box<[VaArg]>", token::kComma);
  }
}

std::string Converter::GetFunctionResultAsString(clang::QualType type) {
  if (type->isVoidType() || UsesReturnSlot(type)) {
    return "()";
  }
  return IsReferenceToObject(type) ? GetReferenceMarkerAsString(type)
                                   : ToString(type);
}

void Converter::ConvertFunctionReturnType(clang::FunctionDecl *decl) {
  auto return_type = decl->getReturnType();
  if (return_type->isVoidType() || UsesReturnSlot(return_type)) {
    return;
  }
  StrCat(token::kArrow);
  if (IsReferenceToObject(return_type)) {
    StrCat(GetReferenceMarkerAsString(return_type));
    return;
  }
  Convert(return_type);
}

void Converter::ConvertFunctionMain(const clang::FunctionDecl *decl) {
  if (decl->getNumParams() == 1) {
    StrCat("pub fn main() { unsafe { __cpp2rust_init_globals(); "
           "libcc2rs::cpp2rust_exit(main_0(::std::env::args().len() as i32) "
           "as i32); } }");
  } else if (decl->getNumParams() != 0U) {
    std::string args = "argv.as_mut_ptr()";
    if (decl->getParamDecl(1)
            ->getType()
            ->getPointeeType()
            ->getPointeeType()
            .isConstQualified()) {
      args += ".cast()";
    }
    if (decl->getNumParams() > 2) {
      args += ", *libcc2rs::environ_unsafe()";
    }
    StrCat(std::format(R"(
pub fn main() {{
    let mut args: Vec<Vec<u8>> = std::env::args().map(|arg| arg.as_bytes().to_vec()).collect();
    args.iter_mut().for_each(|v| v.push(0));
    let mut argv: Vec<*mut libc::c_char> = args.iter().map(|arg| arg.as_ptr() as *mut libc::c_char).collect();
    argv.push(::std::ptr::null_mut());
    unsafe {{
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0((argv.len() - 1) as i32, {}) as i32)
    }}
}})",
                       args));
  } else {
    StrCat("pub fn main() { unsafe { __cpp2rust_init_globals(); "
           "libcc2rs::cpp2rust_exit(main_0() as i32); } }");
  }
}

void Converter::ConvertAbstractClass(clang::CXXRecordDecl *decl) {
  auto trait_name = GetRecordName(decl);
  auto signature =
      std::format("{} {} trait {}", keyword::kPub, keyword_unsafe_, trait_name);
  auto predicate = [](auto *method) {
    return !method->isImplicit() &&
           !clang::isa<clang::CXXDestructorDecl>(method);
  };
  ConvertCXXMethodDecls(decl, signature, predicate);
}

void Converter::ConvertCXXMethodDecls(
    const clang::CXXRecordDecl *decl, const std::string_view signature,
    bool (*predicate)(clang::CXXMethodDecl *)) {
  bool first = true;
  auto convert_method = [&](clang::CXXMethodDecl *method) {
    // An explicit specialization outside of the class, of a member template or
    // of a member of a class template, is visited there.
    if (method->isOutOfLine() && !method->isTemplateInstantiation()) {
      return;
    }
    if (predicate(method) && !GetMethodTrait(method)) {
      if (first) {
        StrCat(signature, token::kOpenCurlyBracket);
        first = false;
      }
      VisitCXXMethodDecl(method);
    }
  };
  ForEachMethod(decl, convert_method);
  if (!first) {
    StrCat(token::kCloseCurlyBracket);
  }
}

Converter::DeferredBlock &
Converter::VirtualMethodsFor(const clang::CXXRecordDecl *decl) {
  return DeferredImpl(
      std::format("{} impl {} for {}", keyword_unsafe_,
                  GetUnsafeTypeAsString(decl->bases_begin()->getType()),
                  GetRecordName(decl)));
}

void Converter::ConvertVirtualMethods(clang::CXXRecordDecl *decl) {
  if (decl->bases_begin() == decl->bases_end() || UsesVTable(decl)) {
    return;
  }
  bool any = false;
  Buffer buf(*this);
  for (auto *method : decl->methods()) {
    if (!method->isImplicit() && method->isVirtual() &&
        !GetRecordTrait(method)) {
      any = true;
      VisitCXXMethodDecl(method);
    }
  }
  auto body = std::move(buf).str();
  if (!any) {
    return;
  }
  VirtualMethodsFor(decl).body += body;
}

// The signature of the entry of method in the virtual table of its class, and
// the names of its arguments after the object.
Converter::VirtualSignature
Converter::GetVirtualSignature(const clang::CXXMethodDecl *method) {
  VirtualSignature signature;
  auto *proto = method->getType()->castAs<clang::FunctionProtoType>();
  signature.object = GetSelfMaybeWithMut(method);
  signature.object.erase(0, std::string_view("this: ").size());
  auto self = signature.object.find("Self");
  signature.object.replace(self, 4, GetRecordName(method->getParent()));
  signature.params = GetFunctionPointerParamTypes(proto);
  auto type = ConvertFunctionPointerType(proto);
  if (auto arrow = type.rfind(") -> "); arrow != std::string::npos) {
    signature.result = type.substr(arrow + 1);
  }
  return signature;
}

std::string Converter::VirtualSignature::Args() const {
  std::string args;
  for (size_t i = 0; i < params.size(); ++i) {
    args += std::format("__a{},", i);
  }
  return args;
}

std::string
Converter::GetVirtualMethodName(const clang::CXXMethodDecl *method) {
  return GetMethodName(method) + "_virtual";
}

std::string Converter::GetCalledMethodPath(const clang::CXXMethodDecl *method,
                                           const clang::MemberExpr *member) {
  auto name = GetCalledMethodName(method, member);
  // The virtual call of a destructor isn't a method of its trait.
  bool in_trait = !clang::isa<clang::CXXDestructorDecl>(method) ||
                  name == GetMethodName(method);
  return std::format("{}::{}",
                     in_trait ? GetUFCSName(method)
                              : GetRecordSpelling(method->getParent()),
                     name);
}

std::string Converter::GetCalledMethodName(const clang::CXXMethodDecl *method,
                                           const clang::MemberExpr *member) {
  if (!method->isVirtual() || !UsesVTable(method->getParent()) ||
      method->hasAttr<clang::FinalAttr>() ||
      method->getParent()->isEffectivelyFinal()) {
    return GetMethodName(method);
  }
  if (member) {
    if (!member->performsVirtualDispatch(ctx_.getLangOpts())) {
      return GetMethodName(method);
    }
    // The class of a variable is known.
    if (auto *ref = clang::dyn_cast<clang::DeclRefExpr>(
            member->getBase()->IgnoreParens());
        ref && !member->isArrow() &&
        !ref->getDecl()->getType()->isReferenceType()) {
      return GetMethodName(method);
    }
  }
  return GetVirtualMethodName(method);
}

void Converter::EmitVPtrField(const clang::CXXRecordDecl *decl) {
  StrCat(std::format("pub __vptr: VPtr<{}_VTable>,", GetRecordName(decl)));
}

std::string Converter::GetVTableName(size_t index) {
  return std::format("__VTABLE_{}", index);
}

void Converter::EmitVPtrWrites(const clang::CXXRecordDecl *decl) {
  if (!UsesVTable(decl)) {
    return;
  }
  size_t index = 0;
  const clang::FieldDecl *virtual_base = nullptr;
  for (const auto &path : GetVPtrPaths(decl)) {
    if (!path.empty() && GetVirtualBasePointer(path.front()) &&
        virtual_base != path.front()) {
      virtual_base = path.front();
      StrCat(std::format("VirtualBase::set_owner({}, {});",
                         GetVirtualBase(GetDelegatingReceiver(), virtual_base),
                         GetDelegatingReceiver()));
    }
    StrCat(ConvertVPtrWrite(path, std::format("VPtr::new(&{}::{})",
                                              GetRecordName(decl),
                                              GetVTableName(index++))));
  }
}

std::string Converter::ConvertVPtrWrite(const BasePath &path,
                                        const std::string &value) {
  std::string object = "this";
  llvm::ArrayRef<clang::FieldDecl *> fields = path;
  if (!path.empty() && GetVirtualBasePointer(path.front())) {
    object = GetVirtualBase(object, path.front());
    fields = fields.drop_front();
  }
  auto field = GetBaseFieldPath(fields);
  return std::format("(&raw mut (*{}).{}{}__vptr).write({});", object, field,
                     field.empty() ? "" : ".", value);
}

std::string Converter::ReadVPtr(const std::string &ptr) {
  return std::format("(*{}).__vptr.get()", ptr);
}

std::string Converter::ConvertDeletedObject(const clang::CXXRecordDecl *decl) {
  clang::QualType type = ctx_.getCanonicalTagType(decl);
  if (HasOwnAllocation(type, /*is_array=*/false)) {
    return ConvertOwnDeletion(type, GetObjectDeallocationFunction(decl));
  }
  std::string destroy;
  if (TypeNeedsDestruction(ctx_.getCanonicalTagType(decl))) {
    destroy = "Destructible::destroy(ReferenceBinding::bind_lvalue(__p));";
  }
  return std::format("{} ::std::mem::drop(Box::from_raw(__p));", destroy);
}

// The entry of the virtual table of decl for the base at path that calls the
// final overrider of method.
std::string Converter::ConvertThunk(const clang::CXXRecordDecl *decl,
                                    const BasePath &path,
                                    const clang::CXXMethodDecl *method) {
  auto signature = GetVirtualSignature(method);
  auto closure = std::format("|__this, {}|", signature.Args());
  // The final overrider is the one of the most derived class that has one.
  auto *record = decl;
  const clang::CXXMethodDecl *overrider = nullptr;
  size_t depth = 0;
  bool is_virtual = !path.empty() && GetVirtualBasePointer(path.front());
  if (is_virtual) {
    // It may be a method of another base, which has the same virtual base.
    overrider = GetFinalOverrider(decl, method);
    record = overrider->getParent();
  }
  while (!overrider && !(overrider = GetOverrider(record, method))) {
    record = path[depth++]->getType()->getAsCXXRecordDecl();
  }
  if (overrider->isPureVirtual()) {
    return std::format("{} pure_virtual_call()", closure);
  }
  // One of a template that isn't instantiated has no body, as the program makes
  // no object of the class.
  if (const auto *pattern = overrider->getTemplateInstantiationPattern();
      pattern && pattern->isDefined() && !overrider->isDefined()) {
    return std::format("{} pure_virtual_call()", closure);
  }
  // The program may not define one that it doesn't call.
  references_.insert(overrider->getCanonicalDecl());
  auto this_type = [&](const clang::CXXRecordDecl *record) {
    clang::QualType type = ctx_.getCanonicalTagType(record);
    return method->isConst() ? type.withConst() : type;
  };
  auto ptr = GetReferredObjectPointer(
      "__this", ctx_.getLValueReferenceType(this_type(method->getParent())));
  if (is_virtual) {
    ptr = ConvertDowncast(ptr, ctx_.getPointerType(this_type(decl)), path,
                          /*never_null=*/true);
    if (auto to_overrider = GetPathToBase(decl, record);
        !to_overrider.empty()) {
      ptr = ConvertUpcast(ptr, ctx_.getPointerType(this_type(record)),
                          to_overrider);
    }
  } else if (depth < path.size()) {
    ptr = ConvertDowncast(ptr, ctx_.getPointerType(this_type(record)),
                          llvm::ArrayRef(path).drop_front(depth),
                          /*never_null=*/true);
  }
  auto call = std::format(
      "{}::{}({}::bind({}), {})", GetUFCSName(overrider),
      GetMethodName(overrider),
      GetReferenceMarker(method->getRefQualifier() == clang::RQ_RValue), ptr,
      signature.Args());
  return std::format("{} {} {{ {} }}", closure, keyword_unsafe_,
                     ConvertCovariantResult(call, overrider->getReturnType(),
                                            method->getReturnType()));
}

// The result of an overrider, or of the method that it overrides, as that of
// the other one.
std::string Converter::ConvertCovariantResult(const std::string &call,
                                              clang::QualType from,
                                              clang::QualType to) {
  if ((!from->isPointerType() && !from->isReferenceType()) ||
      ctx_.hasSameUnqualifiedType(from->getPointeeType(),
                                  to->getPointeeType())) {
    return call;
  }
  auto *source = from->getPointeeType()->getAsCXXRecordDecl();
  auto *target = to->getPointeeType()->getAsCXXRecordDecl();
  if (!source || !target) {
    return call;
  }
  bool upcast = source->isDerivedFrom(target);
  auto path =
      upcast ? GetPathToBase(source, target) : GetPathToBase(target, source);
  auto type = ctx_.getPointerType(to->getPointeeType());
  auto ptr = from->isReferenceType() ? GetReferredObjectPointer("__r", from)
                                     : std::string("__r");
  // An object doesn't know those that it is a virtual base of.
  bool dynamic = !upcast && UsesVTable(source) &&
                 llvm::any_of(path, [](const clang::FieldDecl *field) {
                   return GetBaseOfField(field)->isVirtual();
                 });
  ptr = path.empty() ? ptr
        : upcast     ? ConvertUpcast(ptr, type, path)
        : dynamic    ? ConvertDynamicCastOf(ptr, source, type)
                     : ConvertDowncast(ptr, type, path, /*never_null=*/false);
  if (to->isReferenceType()) {
    ptr = std::format("{}::bind({})",
                      GetReferenceMarker(to->isRValueReferenceType()), ptr);
  }
  return std::format("let __r = {}; {}", call, ptr);
}

// The methods of decl that have an entry in its virtual table.
static std::vector<const clang::CXXMethodDecl *>
GetVTableMethods(const clang::CXXRecordDecl *decl) {
  std::vector<const clang::CXXMethodDecl *> methods;
  for (const auto *method : decl->getDefinition()->methods()) {
    if (method->isVirtual() && !clang::isa<clang::CXXDestructorDecl>(method) &&
        GetIntroducingMethod(method) == method->getCanonicalDecl()) {
      methods.push_back(method);
    }
  }
  return methods;
}

std::string Converter::ConvertVTable(const clang::CXXRecordDecl *decl,
                                     const BasePath &path) {
  auto *base =
      path.empty() ? decl : path.back()->getType()->getAsCXXRecordDecl();
  auto ptr_type = ctx_.getPointerType(ctx_.getCanonicalTagType(decl));
  auto name = GetRecordName(decl);
  auto complete = path.empty() ? "__this"
                               : ConvertDowncast("__this", ptr_type, path,
                                                 /*never_null=*/true);
  std::string out = std::format("{}_VTable {{", GetRecordName(base));
  // The conversions to void*, to the class and to each of its bases.
  std::string casts = std::format(
      "if __type == ::std::any::TypeId::of::<()>() {{ return {}; }}",
      ConvertCastResult(ConvertToVoidPointer("__p")));
  for (const auto &[source, target, to] : GetCastTargets(decl, path)) {
    auto ptr =
        to.empty()
            ? std::string("__p")
            : ConvertUpcast(
                  "__p", ctx_.getPointerType(ctx_.getCanonicalTagType(target)),
                  to);
    casts += std::format(
        "if __type == ::std::any::TypeId::of::<{}>() {{ return {}; }}",
        GetCastKey(source, target), ConvertCastResult(ptr));
  }
  out +=
      std::format("__type: TypeInfo::of::<{}>(c\"{}\"),", name,
                  GetExceptionTypeName(ctx_, ctx_.getCanonicalTagType(decl)));
  out += std::format("__cast: |__this, __type| {} {{ let __p = {}; {} {} }},",
                     keyword_unsafe_, complete, casts, ConvertCastResult(""));
  if (IntroducesVirtualDestructor(base)) {
    out += decl->isAbstract()
               ? "__delete: |_| pure_virtual_call(),"
               : std::format("__delete: |__this| {} {{ let __p = {}; {} }},",
                             keyword_unsafe_, complete,
                             ConvertDeletedObject(decl));
    out += decl->isAbstract()
               ? "__destroy: |_| pure_virtual_call(),"
               : std::format("__destroy: |__this| {} {{ let __p = {}; "
                             "Destructible::destroy(ReferenceBinding::bind_"
                             "lvalue(__p)) }},",
                             keyword_unsafe_, complete);
  }
  for (const auto *method : GetVTableMethods(base)) {
    out += std::format("{}: {},", GetMethodName(method),
                       ConvertThunk(decl, path, method));
  }
  return out + '}';
}

// The type that identifies a conversion in the virtual tables.
std::string Converter::GetCastKey(const clang::CXXRecordDecl *source,
                                  const clang::CXXRecordDecl *target) {
  return source ? std::format("({}, {})", GetRecordName(source),
                              GetRecordName(target))
                : GetRecordName(target);
}

std::string Converter::ConvertCastResult(const std::string &ptr) {
  return ptr.empty() ? "::core::ptr::null_mut()" : ptr + ".cast()";
}

const char *Converter::GetCastResultType() const { return "*mut ()"; }

std::string Converter::ConvertToVoidPointer(const std::string &ptr) {
  return ptr;
}

std::string Converter::ConvertDynamicCastResult(const std::string &result,
                                                clang::QualType type) {
  return std::format("({} as {})", result, ToString(type));
}

// The object that ptr points to, as its first base with a virtual table.
std::string Converter::ConvertToVPtrBase(const std::string &ptr,
                                         const clang::CXXRecordDecl *decl,
                                         const BasePath &path) {
  auto *base =
      path.empty() ? decl : path.back()->getType()->getAsCXXRecordDecl();
  auto type = ctx_.getPointerType(ctx_.getCanonicalTagType(base));
  return path.empty() ? std::format("({} as {})", ptr, ToString(type))
                      : ConvertUpcast(ptr, type, path);
}

// Deletes, or only destroys, the object that __p, a pointer to decl that isn't
// null, is a base of, if decl has a virtual destructor.
std::string
Converter::ConvertVirtualDeleteCall(const clang::CXXRecordDecl *decl,
                                    std::string_view entry) {
  if (!UsesVTable(decl)) {
    return {};
  }
  for (const auto &path : GetVPtrPaths(decl)) {
    auto *base =
        path.empty() ? decl : path.back()->getType()->getAsCXXRecordDecl();
    if (IntroducesVirtualDestructor(base)) {
      return std::format("let __p = {}; let __f = {}.{}; __f(__p);",
                         ConvertToVPtrBase("__p", decl, path), ReadVPtr("__p"),
                         entry);
    }
  }
  return {};
}

bool Converter::ConvertVirtualDelete(clang::CXXDeleteExpr *expr) {
  auto *record = expr->getDestroyedType()->getAsCXXRecordDecl();
  if (expr->isArrayForm() || !record || !record->hasDefinition()) {
    return false;
  }
  auto call = ConvertVirtualDeleteCall(record);
  if (call.empty()) {
    return false;
  }
  PushBrace block(*this);
  StrCat(std::format("let __p = {};", ConvertFreshRValue(expr->getArgument())),
         "if !__p.is_null()");
  PushBrace not_null(*this);
  StrCat(call);
  return true;
}

// The calls of the destructor that the dynamic type of an object selects.
void Converter::EmitVirtualDestructors(const clang::CXXRecordDecl *decl) {
  auto call = ConvertVirtualDeleteCall(decl);
  if (call.empty()) {
    return;
  }
  auto name = GetRecordName(decl);
  auto type = ctx_.getCanonicalTagType(decl);
  StrCat(std::format("impl {} {{ {} fn delete_virtual(__p: {}) {{ {} }} }}",
                     name, keyword_unsafe_, ToString(ctx_.getPointerType(type)),
                     call));
  StrCat(std::format(
      "impl {0} {{ {1} fn destroy_virtual(this: LvalueRef<{0}>) {{ "
      "let __p = {2}; {3} }} }}",
      name, keyword_unsafe_,
      GetReferredObjectPointer("this", ctx_.getLValueReferenceType(type)),
      ConvertVirtualDeleteCall(decl, "__destroy")));
}

std::string Converter::GetGenericPointer(const std::string &type) const {
  return "*mut " + type;
}

// The name of the type of an object, or null for the object at a null pointer.
// The other uses of typeid don't depend on objects.
bool Converter::VisitCXXTypeidExpr(clang::CXXTypeidExpr *expr) {
  auto *object = expr->getExprOperand();
  auto *record = object->getType()->getAsCXXRecordDecl();
  if (!UsesVTable(record)) {
    ReportUnsupported("typeid of an object of a library class");
  }
  EmitFresh(std::format(
      "{{ let __p: {} = {}; if __p.is_null() {{ {} }} else {{ let __p = {}; "
      "{}.__type.{}() }} }}",
      GetUnboxedTypeAsString(
          ctx_.getPointerType(object->getType().withConst())),
      ConvertFreshPointer(object), GetDefaultAsString(expr->getType()),
      ConvertToVPtrBase("__p", record, GetVPtrPaths(record).front()),
      ReadVPtr("__p"), GetTypeNameFunction()));
  return false;
}

// The cast of ptr, which points to an object of record, to the pointer type.
std::string Converter::ConvertDynamicCastOf(const std::string &ptr,
                                            const clang::CXXRecordDecl *record,
                                            clang::QualType type) {
  auto target = type->getPointeeType();
  return std::format(
      "{{ let __p = {}; if __p.is_null() {{ {} }} else {{ let __p = {}; "
      "let __f = {}.__cast; {} }} }}",
      ptr, GetDefaultAsString(type),
      ConvertToVPtrBase("__p", record, GetVPtrPaths(record).front()),
      ReadVPtr("__p"),
      ConvertDynamicCastResult(
          std::format(
              "__f({}, ::std::any::TypeId::of::<{}>())", CopyPointer("__p"),
              target->isVoidType()
                  ? "()"
                  : GetCastKey(NamesCastSource(record) ? record : nullptr,
                               target->getAsCXXRecordDecl())),
          type));
}

void Converter::ConvertDynamicCast(clang::CXXDynamicCastExpr *expr) {
  auto *sub_expr = expr->getSubExpr();
  bool is_pointer = expr->getType()->isPointerType();
  auto source =
      is_pointer ? sub_expr->getType()->getPointeeType() : sub_expr->getType();
  auto *record = source->getAsCXXRecordDecl();
  if (!UsesVTable(record)) {
    ReportUnsupported("dynamic_cast of an object of a library class");
  }
  auto target = is_pointer ? expr->getType()->getPointeeType()
                           : expr->getType().getNonReferenceType();
  auto cast = ConvertDynamicCastOf(is_pointer ? ConvertFreshRValue(sub_expr)
                                              : ConvertFreshPointer(sub_expr),
                                   record, ctx_.getPointerType(target));
  if (is_pointer) {
    EmitFresh(cast);
    return;
  }
  cast = std::format("{{ let __p = {}; assert!(!__p.is_null(), "
                     "\"std::bad_cast\"); __p }}",
                     cast);
  if (isAddrOf()) {
    EmitFresh(cast);
  } else {
    EmitPointee(cast, target, /*fresh=*/true);
  }
}

std::string Converter::CopyPointer(const std::string &ptr) { return ptr; }

void Converter::EmitVTables(clang::CXXRecordDecl *decl) {
  if (!UsesVTable(decl)) {
    return;
  }
  auto name = GetRecordName(decl);
  auto ptr_type = ToString(ctx_.getPointerType(ctx_.getCanonicalTagType(decl)));
  if (HasVPtr(decl)) {
    StrCat(std::format("pub struct {}_VTable", name));
    PushBrace brace(*this);
    StrCat("pub __type: TypeInfo,",
           std::format("pub __cast: {} fn({}, ::std::any::TypeId) -> {},",
                       keyword_unsafe_, ptr_type, GetCastResultType()));
    if (IntroducesVirtualDestructor(decl)) {
      StrCat(
          std::format("pub __delete: {0} fn({1}), pub __destroy: {0} fn({1}),",
                      keyword_unsafe_, ptr_type));
    }
    for (const auto *method : GetVTableMethods(decl)) {
      auto signature = GetVirtualSignature(method);
      StrCat(std::format("pub {}: {} fn({}, {}) {},", GetMethodName(method),
                         keyword_unsafe_, signature.object,
                         llvm::join(signature.params, ","), signature.result));
    }
  }
  StrCat(keyword::kImpl, name);
  PushBrace impl_brace(*this);
  size_t index = 0;
  for (const auto &path : GetVPtrPaths(decl)) {
    auto *base =
        path.empty() ? decl : path.back()->getType()->getAsCXXRecordDecl();
    StrCat(std::format("const {}: {}_VTable = {};", GetVTableName(index++),
                       GetRecordName(base), ConvertVTable(decl, path)));
  }
  // The methods that call the entries of the virtual table.
  for (const auto *method : decl->methods()) {
    if (!method->isVirtual() || clang::isa<clang::CXXDestructorDecl>(method)) {
      continue;
    }
    auto signature = GetVirtualSignature(method);
    std::string params;
    for (size_t i = 0; i < signature.params.size(); ++i) {
      params += std::format("__a{}: {},", i, signature.params[i]);
    }
    StrCat(std::format("pub {} fn {}(this: {}, {}) {}", keyword_unsafe_,
                       GetVirtualMethodName(method), signature.object, params,
                       signature.result));
    PushBrace body(*this);
    auto *introducer = GetIntroducingMethod(method);
    auto *base = introducer->getParent();
    clang::QualType object = ctx_.getCanonicalTagType(decl);
    clang::QualType base_object = ctx_.getCanonicalTagType(base);
    if (method->isConst()) {
      object.addConst();
      base_object.addConst();
    }
    auto ptr =
        GetReferredObjectPointer("this", ctx_.getLValueReferenceType(object));
    if (introducer == method->getCanonicalDecl()) {
      StrCat(std::format("let __f = {}.{}; __f(this, {})", ReadVPtr(ptr),
                         GetMethodName(method), signature.Args()));
      continue;
    }
    ptr = ConvertUpcast(ptr, ctx_.getPointerType(base_object),
                        GetPathToBase(decl, base));
    StrCat(ConvertCovariantResult(
        std::format(
            "{}::{}({}::bind({}), {})", GetRecordName(base),
            GetVirtualMethodName(introducer),
            GetReferenceMarker(method->getRefQualifier() == clang::RQ_RValue),
            ptr, signature.Args()),
        introducer->getReturnType(), method->getReturnType()));
  }
}

bool Converter::ConvertOutOfLineVirtualMethod(clang::CXXMethodDecl *decl) {
  auto *record = decl->getParent();
  if (record->bases_begin() == record->bases_end()) {
    return false;
  }
  Buffer buf(*this);
  auto emitted = ConvertCXXMethodDecl(decl);
  VirtualMethodsFor(record).body += std::move(buf).str();
  return emitted;
}

void Converter::AddSpecialMemberDerives(const clang::RecordDecl *decl,
                                        std::vector<const char *> &attrs) {
  auto implements = [&](const RecordTrait &trait) {
    return ImplementsRecordTrait(decl, trait);
  };
  auto derive = [&](const RecordTrait &trait,
                    std::initializer_list<const RecordTrait *> provided) {
    attrs.emplace_back(trait.name);
    for (const auto *provided_trait : provided) {
      converted_record_traits_.emplace(GetRecordName(decl),
                                       provided_trait->name);
    }
  };
  bool trivial_default = IsTriviallyDefaultConstructible(decl);
  bool trivially_copyable = RecordDerivesTriviallyCopyable(decl);
  if (trivial_default && !trivially_copyable) {
    attrs.emplace_back(kTriviallyDefaultConstructible.name);
  }
  if (!implements(kDestructible) && !trivially_copyable) {
    attrs.emplace_back(kDestructible.name);
    if (auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
        cxx && cxx->hasTrivialDestructor()) {
      attrs.emplace_back(kTriviallyDestructible.name);
    }
  }
  if (!GetMemberwiseMethods(decl).empty()) {
    attrs.emplace_back(kMemberwise.name);
  }
  if (trivially_copyable) {
    // A trivial class is also trivially default constructible.
    derive(trivial_default ? kTrivial : kTriviallyCopyable,
           {&kCopyAssignable, &kMoveAssignable, &kDestructible});
    return;
  }
  // The derived copy assignment copies with Clone.
  bool copies = (decl->isUnion() && !HasObjectInUnion(decl)) ||
                (RecordImplementsClone(decl) && !HasUserCopyConstructor(decl));
  bool writes_copy = implements(kCopyAssignable);
  if (copies && !writes_copy) {
    derive(kCopyAssignable, {&kCopyAssignable});
  }
  // A move assignment that the record doesn't write moves by copying.
  if (!implements(kMoveAssignable) && (copies || writes_copy)) {
    derive(kMoveAssignable, {&kMoveAssignable});
  }
}

std::vector<const char *>
Converter::GetMemberwiseMethods(const clang::RecordDecl *decl) {
  auto methods = GetDerivedCopyOrMoves(decl);
  // An assignment that calls a pure one of a base can't be used.
  auto *cxx = clang::dyn_cast<clang::CXXRecordDecl>(decl);
  bool pure = cxx && cxx->hasDefinition() &&
              llvm::any_of(cxx->bases(), [](const auto &base) {
                auto *record = base.getType()->getAsCXXRecordDecl();
                return record &&
                       llvm::any_of(record->methods(), [](const auto *method) {
                         return method->isCopyAssignmentOperator() &&
                                method->isPureVirtual() && !method->hasBody();
                       });
              });
  if (pure || RecordDerivesTriviallyCopyable(decl)) {
    // Which has the assignments.
    std::erase_if(methods, [](llvm::StringRef method) {
      return method == kCopyAssignable.method ||
             method == kMoveAssignable.method;
    });
  }
  return methods;
}

bool Converter::RecordDerivesTriviallyCopyable(const clang::RecordDecl *decl) {
  return ((decl->isUnion() && !HasObjectInUnion(decl)) ||
          RecordImplementsClone(decl)) &&
         IsTriviallyCopyable(decl);
}

bool Converter::RecordImplementsClone(const clang::RecordDecl *decl) {
  return HasDefaultedCopyConstructor(decl) ||
         GetUserDefinedCopyConstructor(decl) != nullptr;
}

void Converter::AddUnionDefaultTrait(const clang::RecordDecl *decl) {
  if (IsTriviallyDefaultConstructible(decl) ||
      !HasValueDefaultConstructor(decl)) {
    return;
  }
  StrCat(keyword::kImpl, "Default for", GetRecordName(decl));
  PushBrace impl_brace(*this);
  StrCat("fn default() -> Self");
  PushBrace fn_brace(*this);
  for (auto *field : decl->fields()) {
    if (auto *init = field->getInClassInitializer()) {
      StrCat(keyword_unsafe_);
      PushBrace unsafe_brace(*this);
      ConvertUnionValue(ctx_.getCanonicalTagType(decl), field, init);
      return;
    }
  }
  StrCat(GetZeroUnionAsString(ctx_.getCanonicalTagType(decl)));
}

std::string Converter::GetZeroUnionAsString(clang::QualType type) {
  return "unsafe { std::mem::zeroed() }";
}

void Converter::AddDefaultTrait(const clang::RecordDecl *decl) {
  if (decl->isUnion()) {
    AddUnionDefaultTrait(decl);
    return;
  }
  auto *default_ctor = GetConvertedDefaultConstructor(decl);
  if (default_ctor && !IsTriviallyDefaultConstructible(decl) &&
      HasValueDefaultConstructor(decl) &&
      converted_record_traits_.emplace(GetRecordName(decl), "Default").second) {
    StrCat(keyword::kImpl, "Default for", GetRecordName(decl));
    PushBrace impl_brace(*this);
    StrCat("fn default() -> Self");
    PushBrace fn_brace(*this);
    StrCat(keyword_unsafe_);
    PushBrace unsafe_brace(*this);
    ConvertDefaultValue(clang::cast<clang::CXXRecordDecl>(decl), default_ctor);
  }
}

void Converter::ConvertDefaultValue(const clang::CXXRecordDecl *decl,
                                    const clang::CXXConstructorDecl *ctor) {
  auto *definition =
      clang::cast<clang::CXXConstructorDecl>(ctor->getDefinition());
  StrCat(GetRecordName(decl));
  PushBrace brace(*this);
  ConvertFieldValues(decl, [&](const clang::FieldDecl *field) {
    return GetFieldInitializer(definition, field);
  });
}

std::vector<const char *>
Converter::GetTrueTypeTraits(const clang::RecordDecl *decl) {
  auto type = ctx_.getCanonicalTagType(decl);
  std::vector<const char *> attributes;
  if (EvaluateTypeTrait(GetSema(), clang::TT_IsNothrowConstructible,
                        {type, ctx_.getRValueReferenceType(type)})) {
    attributes.push_back("is_nothrow_move_constructible");
  }
  if (EvaluateTypeTrait(
          GetSema(), clang::TT_IsConstructible,
          {type, ctx_.getLValueReferenceType(type.withConst())})) {
    attributes.push_back("is_copy_constructible");
  }
  if (SatisfiesStdConcept(GetSema(), "three_way_comparable", {type})) {
    attributes.push_back("is_three_way_comparable");
  }
  return attributes;
}

void Converter::ConvertFieldInit(const clang::FieldDecl *field,
                                 clang::Expr *init) {
  if (!init) {
    StrCat(GetDefaultAsString(field->getType()));
  } else if (EmitsReprCForRecords() &&
             field->getType()->isIncompleteArrayType()) {
    StrCat("[]");
    auto *array = ctx_.getAsConstantArrayType(init->getType());
    if (array && !array->isZeroSize()) {
      flexible_init_ = {init, ctx_.getFieldOffset(field) / 8};
    }
  } else if (IsTruncatedBitField(ctx_, field) && !IsPackedBitField(field) &&
             !FitsBitField(ctx_, field, init)) {
    std::string value;
    {
      Buffer buf(*this);
      ConvertVarInit(field->getType(), init);
      value = std::move(buf).str();
    }
    StrCat(TruncateToBitField(field, std::move(value)));
  } else {
    ConvertVarInit(field->getType(), init);
  }
}

void Converter::EmitByteSizeAttr(const clang::RecordDecl *decl) {}

void Converter::ConvertUnsignedArithBinaryOperator(clang::BinaryOperator *op,
                                                   clang::Expr *expr,
                                                   std::string_view value) {
  StrCat(token::kDot);
  auto opcode = op->getOpcode();
  switch (opcode) {
  case clang::BinaryOperator::Opcode::BO_Add:
  case clang::BinaryOperator::Opcode::BO_AddAssign:
    StrCat("wrapping_add");
    break;
  case clang::BinaryOperator::Opcode::BO_Sub:
  case clang::BinaryOperator::Opcode::BO_SubAssign:
    StrCat("wrapping_sub");
    break;
  case clang::BinaryOperator::Opcode::BO_Mul:
  case clang::BinaryOperator::Opcode::BO_MulAssign:
    StrCat("wrapping_mul");
    break;
  case clang::BinaryOperator::Opcode::BO_Div:
  case clang::BinaryOperator::Opcode::BO_DivAssign:
    StrCat("wrapping_div");
    break;
  case clang::BinaryOperator::Opcode::BO_Rem:
  case clang::BinaryOperator::Opcode::BO_RemAssign:
    StrCat("wrapping_rem");
    break;
  default:
    // FIXME: improve error handling
    llvm::errs() << "unsupported unsigned binary operator: " << opcode << '\n';
    op->dump();
    assert(0);
  }
  PushParen paren(*this);

  auto type = op->getType();
  bool is_pointer_plus_integer_op = false;

  if (auto *assign = llvm::dyn_cast<clang::CompoundAssignOperator>(op)) {
    if (op->getLHS()->getType()->isPointerType() &&
        op->getRHS()->getType()->isIntegralOrEnumerationType()) {
      type = op->getRHS()->getType();
      is_pointer_plus_integer_op = true;
    } else {
      type = assign->getComputationResultType();
    }
  }
  if (value.empty()) {
    ConvertUnsignedArithOperand(expr, type);
  } else {
    StrCat(ConvertScalarCast(std::string(value), expr->getType(), type));
  }
  if (is_pointer_plus_integer_op) {
    StrCat("as usize");
  }
}

void Converter::ConvertAddrOf(clang::Expr *expr, clang::QualType pointer_type) {
  assert(pointer_type->isPointerType());
  if (auto ase =
          clang::dyn_cast<clang::ArraySubscriptExpr>(expr->IgnoreParens())) {
    auto base = ase->getBase();
    auto inner = base->IgnoreImplicit();
    if (base->IgnoreCasts()->getType()->isArrayType() &&
        IsFlexibleArrayMemberAccess(ctx_, inner)) {
      EmitFlexibleArrayElementPtr(
          inner, ase->getIdx(),
          !pointer_type->getPointeeType().isConstQualified());
      MarkFresh();
      return;
    }
    // The element after the last one has an address, too.
    if (base->IgnoreParenImpCasts()->getType()->isArrayType() &&
        !IsStringLiteralExpr(base->IgnoreParenImpCasts()) &&
        !(IsInArrayBounds(ctx_, ase) &&
          AreRowsInBounds(ctx_, base->IgnoreParenImpCasts()))) {
      ConvertPointerOffset(base, ase->getIdx(), /*is_addition=*/true);
      ConvertCast(pointer_type);
      return;
    }
  }
  auto *cond =
      clang::dyn_cast<clang::AbstractConditionalOperator>(expr->IgnoreParens());
  if (IsReferenceType(expr) || IsStringLiteralExpr(expr) ||
      pointer_type->isFunctionPointerType() || (cond && cond->isLValue())) {
    PushExprKind push(*this, ExprKind::AddrOf);
    Convert(expr);
  } else {
    bool is_const = pointer_type->getPointeeType().isConstQualified();
    if (IsGlobalVar(expr) || IsUnalignedField(expr)) {
      StrCat("&raw", is_const ? keyword::kConst : keyword_mut_);
    } else {
      StrCat(token::kRef, is_const ? "" : keyword_mut_);
    }
    PushExprKind push(*this, ExprKind::LValue);
    Convert(expr);
    ConvertCast(pointer_type);
    MarkFresh();
  }
}

void Converter::ConvertMemberPtr(clang::UnaryOperator *expr) {
  auto *ref = clang::cast<clang::DeclRefExpr>(expr->getSubExpr());
  if (auto *type = expr->getType()->castAs<clang::MemberPointerType>();
      type->isMemberFunctionPointer()) {
    // One of the library refers to a function that calls it.
    if (auto *wrapper = clang::dyn_cast<clang::FunctionDecl>(ref->getDecl());
        wrapper && !clang::isa<clang::CXXMethodDecl>(wrapper)) {
      StrCat("MemberFunctionPointer::new");
      PushParen paren(*this);
      ConvertFunctionToFunctionPointer(wrapper);
      return;
    }
    ConvertMemberFunctionPtr(clang::cast<clang::CXXMethodDecl>(ref->getDecl()),
                             type);
    return;
  }
  EmitFresh(GetMemberPtrAsString(ref->getDecl()));
}

void Converter::ConvertMemberFunctionPtr(const clang::CXXMethodDecl *method,
                                         const clang::MemberPointerType *type) {
  if (!TakesReferenceReceiver(method) || !IsUserDefinedDecl(method)) {
    ReportUnsupported(llvm::Twine("a pointer to the member function '") +
                      method->getQualifiedNameAsString() +
                      "', which is not one in Rust");
  }
  auto pointer = GetMemberFunctionAsPointer(ctx_, type);
  StrCat("MemberFunctionPointer::new");
  PushParen paren(*this);
  ScopedValue member(is_member_function_type_, true);
  EmitFunctionPointer(
      std::format("{}::{}", GetUFCSName(method),
                  GetCalledMethodName(method, nullptr)),
      pointer->getPointeeType()->castAs<clang::FunctionProtoType>());
}

// The pointers to the members of a class as those of another one of the same
// hierarchy.
void Converter::ConvertMemberPtrCast(clang::CastExpr *expr) {
  auto *from =
      expr->getSubExpr()->getType()->castAs<clang::MemberPointerType>();
  auto *to = expr->getType()->castAs<clang::MemberPointerType>();
  bool to_derived = expr->getCastKind() == clang::CK_BaseToDerivedMemberPointer;
  auto *base = (to_derived ? from : to)->getMostRecentCXXRecordDecl();
  auto *derived = (to_derived ? to : from)->getMostRecentCXXRecordDecl();
  auto path = GetPathToBase(derived->getDefinition(), base->getDefinition());
  if (path.empty()) {
    Convert(expr->getSubExpr());
    return;
  }
  if (from->isMemberDataPointer()) {
    EmitFresh(std::format("({}).convert({})", ToString(expr->getSubExpr()),
                          GetOffsetInDerived(path, to_derived)));
    return;
  }
  EmitFresh(ConvertMemberFunctionPtrCast(expr, path, to_derived));
}

std::string
Converter::GetOffsetInDerived(llvm::ArrayRef<clang::FieldDecl *> path,
                              bool to_derived) {
  std::string offset;
  for (auto *field : path) {
    offset += (offset.empty() ? "" : " + ") + GetFieldOffsetAsString(field);
  }
  return std::format("{}(({}) as isize)", to_derived ? "" : "-", offset);
}

std::string
Converter::GetMemberFunctionTypeAsString(const clang::MemberPointerType *type) {
  ScopedValue member(is_member_function_type_, true);
  return ConvertFunctionPointerType(GetMemberFunctionAsPointer(ctx_, type)
                                        ->getPointeeType()
                                        ->castAs<clang::FunctionProtoType>());
}

std::string
Converter::ConvertMemberFunctionPtrCast(clang::CastExpr *expr,
                                        llvm::ArrayRef<clang::FieldDecl *> path,
                                        bool to_derived) {
  auto *to = expr->getType()->castAs<clang::MemberPointerType>();
  return std::format("({}).convert::<{} {}>({})", ToString(expr->getSubExpr()),
                     keyword_unsafe_, GetMemberFunctionTypeAsString(to),
                     path.empty() ? "0" : GetOffsetInDerived(path, to_derived));
}

std::string Converter::GetMemberPtrAsString(const clang::ValueDecl *member) {
  std::vector<std::string> offsets;
  for (auto *field : GetFieldPath(member)) {
    if (field->getParent()->isUnion()) {
      continue;
    }
    offsets.push_back(GetFieldOffsetAsString(field));
  }
  if (offsets.empty()) {
    return "DataMemberPointer::from_offset(0)";
  }
  if (offsets.size() == 1) {
    return std::format("DataMemberPointer::from_offset({} as isize)",
                       offsets.front());
  }
  std::string sum;
  for (const auto &offset : offsets) {
    if (!sum.empty()) {
      sum += " + ";
    }
    sum += offset;
  }
  return std::format("DataMemberPointer::from_offset(({}) as isize)", sum);
}

std::string Converter::GetFieldOffsetAsString(const clang::FieldDecl *field) {
  return std::format("::std::mem::offset_of!({}, {})",
                     GetRecordName(field->getParent()),
                     GetNamedDeclAsString(field));
}

void Converter::ConvertMemberPtrAccess(clang::BinaryOperator *expr) {
  auto object = ConvertMemberPtrObject(expr);
  auto member = ConvertRValue(expr->getRHS());
  auto ptr = GetMemberOfObjectAsString(std::move(object), std::move(member),
                                       expr->getType());
  if (isAddrOf()) {
    EmitFresh(ptr);
    return;
  }
  EmitPointee(std::move(ptr), expr->getType(), /*fresh=*/true);
}

std::string Converter::ConvertMemberPtrObject(clang::BinaryOperator *expr) {
  auto *object = expr->getLHS();
  if (expr->getOpcode() == clang::BO_PtrMemI) {
    return std::format("({})", ConvertRValue(object));
  }
  Buffer buf(*this);
  {
    PushParen paren(*this);
    auto type = ctx_.getPointerType(object->getType());
    ConvertAddrOf(object, type);
    if (auto *cast = clang::dyn_cast<clang::CastExpr>(object->IgnoreParens());
        cast && IsDerivedToBase(cast)) {
      // The address of a base is a reference to it.
      StrCat(keyword::kAs, ToString(type));
    }
  }
  return std::move(buf).str();
}

std::string Converter::GetMemberOfObjectAsString(std::string object,
                                                 std::string member,
                                                 clang::QualType type) {
  return std::format("{}.wrapping_byte_offset(({}).offset()).cast::<{}>()",
                     object, member, ToString(type));
}

void Converter::EmitDeref(std::string inner, clang::QualType pointee_type) {
  auto wrap = std::exchange(autoref_mut_, std::nullopt);
  PushParen outer(*this, wrap.has_value());
  if (wrap) {
    StrCat(*wrap ? "&mut" : "&");
  }
  PushParen paren(*this);
  StrCat(GetPointerDerefPrefix(pointee_type), std::move(inner));
  SetValueFreshness(pointee_type);
}

void Converter::EmitPointee(std::string ptr, clang::QualType pointee_type,
                            bool fresh) {
  EmitDeref(std::move(ptr), pointee_type);
}

void Converter::ConvertDeref(clang::Expr *expr) {
  if (isAddrOf()) {
    Convert(expr);
  } else {
    std::string pointer;
    {
      ScopedValue no_autoref(autoref_mut_, std::nullopt);
      pointer = ToString(expr);
    }
    EmitDeref(std::move(pointer), expr->getType()->getPointeeType());
  }
}

void Converter::ConvertArrow(clang::Expr *expr) { ConvertDeref(expr); }

void Converter::ConvertCast(clang::QualType qual_type, clang::QualType from,
                            int line) {
  log() << "[ConvertCast] Called from line " << line << '\n';
  // Rust only casts bools to integers.
  if (!from.isNull() && from->isBooleanType() && qual_type->isFloatingType()) {
    StrCat(keyword::kAs, "u8");
  }
  StrCat(keyword::kAs, GetUnsafeTypeAsString(qual_type));
}

Converter::TempMaterializationCtx
Converter::CollectRefBindingTempArgs(clang::CallExpr *expr) {
  TempMaterializationCtx ctx(expr->getNumArgs());
  for (unsigned i = 0; i < expr->getNumArgs(); ++i) {
    ctx.materialized_args[i] = GetRefBindingTempType(ctx_, expr, i);
  }
  return ctx;
}

std::string Converter::TempMaterializationCtx::Wrap(std::string str) const {
  if (temporary_bindings.empty()) {
    return str;
  }
  return std::format("{{ {} {} }}", temporary_bindings, str);
}

const std::string &Converter::TempMaterializationCtx::GetOrMaterialize(
    unsigned argument_num,
    llvm::function_ref<std::pair<std::string, std::string>(clang::QualType)>
        materialize_fn) {
  auto &str = materialized_refs_.at(argument_num);
  if (!str.empty()) {
    return str;
  }

  if (auto m = materialized_args.at(argument_num)) {
    auto [binding, ref] = materialize_fn(*m);
    temporary_bindings += std::move(binding);
    str = std::move(ref);
    return str;
  }

  static const std::string empty_str;
  return empty_str;
}

void Converter::PlaceholderCtx::dump() const {
  llvm::errs() << "is_receiver: " << is_receiver
               << ", is_cpp_ptr: " << is_cpp_ptr
               << ", maps_to_rust_ptr: " << maps_to_rust_ptr
               << ", declared_in_rule_as_rust_ptr: "
               << declared_in_rule_as_rust_ptr
               << ", access: " << static_cast<int>(access)
               << ", arg_idx: " << arg_idx
               << ", materialize_idx: " << materialize_idx << '\n';
}

std::string Converter::GetWordCast(clang::Expr *expr, unsigned index) {
  auto type = GetParamType(expr, index);
  if (!type || !(*type)->isIntegerType()) {
    return "";
  }
  auto is_word = [](llvm::StringRef type) {
    return type == "usize" || type == "u64";
  };
  auto from = Mapper::Map(*this, *type);
  auto to = Mapper::GetParamType(*this, expr, index);
  return from != to && is_word(from) && is_word(to) ? to : "";
}

std::string Converter::ConvertPlaceholder(clang::Expr *expr, clang::Expr *arg,
                                          const PlaceholderCtx &ph_ctx) {
  bool is_call = clang::isa<clang::CallExpr, clang::CXXConstructExpr>(expr);
  ScopedValue inline_args(
      inline_temporaries_,
      rule_temporaries_in_place_ && !ph_ctx.conditional &&
          (is_call ? !CallCanReturnArg(ctx_, expr, ph_ctx.arg_idx)
                   : inline_temporaries_));
  if (ph_ctx.declared_in_rule_as_rust_ptr && arg->getType()->isArrayType()) {
    // A reference to an object of any type can be bound to the array.
    if (NormalizeType(Mapper::GetParamType(*this, expr, ph_ctx.arg_idx))
            .contains(NormalizeType(GetUnboxedTypeAsString(arg->getType())))) {
      Buffer buf(*this);
      PushExprKind push(*this, ExprKind::RValue);
      ConvertAddrOf(arg, ctx_.getPointerType(arg->getType()));
      return std::move(buf).str();
    }
    return ConvertElementPtr(arg);
  }
  bool borrows = RuleRegistry::BorrowsArg(ctx_, expr, ph_ctx.arg_idx);
  if (auto type = GetParamType(expr, ph_ctx.arg_idx);
      borrows || (type && IsMutableLvalueReference(*type) &&
                  RuleRegistry::PassesObject(ctx_, expr, ph_ctx.arg_idx))) {
    auto place = (borrows ? "" : "&mut ") + ConvertLValue(arg);
    // The rule uses the borrow.
    MarkNotFresh();
    return place;
  }

  if (auto *init =
          RuleRegistry::BuildParamConversion(ctx_, expr, ph_ctx.arg_idx, arg)) {
    Buffer buf(*this);
    PushExprKind push(*this, ExprKind::RValue);
    ConvertInit(init->getType(), init);
    return std::move(buf).str();
  }

  if (auto *literal = clang::dyn_cast<clang::StringLiteral>(
          arg->IgnoreParens()->IgnoreImplicit());
      literal && arg->getType()->isArrayType() &&
      !IsCodeUnitStringLiteral(literal)) {
    MarkFresh();
    return GetCharArrayLiteral(literal);
  }

  if (ph_ctx.needs_materialization()) {
    auto materialized = ph_ctx.materialize_ctx->GetOrMaterialize(
        static_cast<unsigned>(ph_ctx.materialize_idx),
        [this, arg, &ph_ctx](clang::QualType type) {
          auto temporary = CreateTemporary(arg, type);
          if (rule_temporaries_in_place_ && !ph_ctx.conditional) {
            return std::pair(std::string(), temporary.Expression());
          }
          return std::pair(std::move(temporary.binding),
                           std::move(temporary.ref));
        });
    // The temporary is initialized in a statement, which ends its borrows.
    if (!materialized.empty()) {
      borrows_ = false;
      return materialized;
    }
  }

  // A pointer to the elements of the container is a new pointer, whatever the
  // rule does with it.
  if ((ph_ctx.needs_pointer_receiver() || ph_ctx.needs_ptr_wrap()) &&
      ParamIsElementPtr(expr, arg, ph_ctx.arg_idx)) {
    return ConvertElementPtr(arg);
  }

  if (ph_ctx.needs_pointer_receiver()) {
    // A reference marker is bound to the pointer, which it takes by value
    // and does not cast.
    bool binds = RuleRegistry::ParamBindsReference(ctx_, expr, ph_ctx.arg_idx);
    auto param_type = binds ? std::string()
                            : Mapper::GetParamType(*this, expr, ph_ctx.arg_idx);
    bool borrowed =
        !binds && (ph_ctx.access == TranslationRule::Access::kBorrow ||
                   ph_ctx.access == TranslationRule::Access::kBorrowMut);
    PushExprKind push(*this, borrowed ? ExprKind::Object : ExprKind::XValue);
    return ConvertPointerReceiver(arg, param_type, ph_ctx.implicit_convert_to);
  }

  // A container reached through a pointer, e.g., a reference, is indexed
  // through an explicit reference to it.
  ScopedValue autoref(
      autoref_mut_,
      ph_ctx.is_index_base
          ? std::optional(ph_ctx.access == TranslationRule::Access::kBorrowMut)
          : std::nullopt);

  // A rule borrows the object that a conditional selects, not a copy of it.
  if (auto *cond = clang::dyn_cast<clang::ConditionalOperator>(
          arg->IgnoreParenNoopCasts(ctx_));
      cond && cond->isLValue() &&
      Mapper::GetParamType(*this, expr, ph_ctx.arg_idx).starts_with('&')) {
    arg = MakeDeref(ctx_, MakeConditionalAddrOf(ctx_, cond));
  }

  if (ph_ctx.needs_object_receiver()) {
    if (ph_ctx.by_ref && ph_ctx.needs_lvalue()) {
      return ConvertBorrowMut(MakeDeref(ctx_, arg));
    }
    Buffer buf(*this);
    PushExprKind push(*this, ExprKind::RValue);
    ConvertDeref(arg);
    return std::move(buf).str();
  }

  if (ph_ctx.needs_ptr_wrap()) {
    // A parameter object is initialized by a prvalue, and bound to.
    if (clang::isa<clang::MaterializeTemporaryExpr>(arg) ||
        (arg->isPRValue() &&
         RuleRegistry::ParamBindsReference(ctx_, expr, ph_ctx.arg_idx))) {
      return CreateTemporary(
                 arg, ctx_.getLValueReferenceType(
                          ph_ctx.implicit_convert_to.value_or(arg->getType())))
          .Expression();
    }
    // A reference parameter binds to an object of the same C++ type, whose
    // Rust type may differ, e.g., size_t and unsigned long.
    if (auto param_type = GetParamType(expr, ph_ctx.arg_idx);
        param_type && (*param_type)->isReferenceType() &&
        NeedsImplicitPointeeCast(*this, arg, *param_type)) {
      auto ptr = ConvertFreshObject(arg);
      PushExprKind push(*this, ExprKind::AddrOf);
      return ConvertPointeeCast(std::move(ptr), arg, *param_type);
    }
    return ConvertFreshObject(arg);
  }

  // A pointer that the rule takes by value is not the object it modifies.
  if (ph_ctx.needs_lvalue() && ph_ctx.is_cpp_ptr &&
      ph_ctx.declared_in_rule_as_rust_ptr && ph_ctx.implicit_convert_to &&
      NeedsImplicitPointeeCast(*this, arg, *ph_ctx.implicit_convert_to)) {
    return ConvertFreshRValue(arg, ph_ctx.implicit_convert_to);
  }

  if (ph_ctx.needs_lvalue()) {
    return ConvertBorrowMut(arg);
  }

  // The rule takes the argument by value from an rvalue reference parameter,
  // e.g., push_back(T &&), and so C++ moves it.
  if (MovesRuleArg(expr, ph_ctx.arg_idx, arg, ph_ctx.access)) {
    if (auto *record = arg->getType()->getAsCXXRecordDecl();
        record && IsUserDefinedDecl(record)) {
      if (auto moved = ConvertMoveConstruction(arg)) {
        return *moved;
      }
      if (TypeIsCopyable(arg->getType())) {
        return ConvertRValue(arg);
      }
      return ConvertFreshRValue(arg);
    }
  }

  // C++ constructs the object from a temporary too, e.g., push_back(T(1)),
  // which runs user code only for a user-defined type.
  if (auto *record = arg->getType()->getAsCXXRecordDecl();
      record && IsUserDefinedDecl(record) &&
      clang::isa<clang::MaterializeTemporaryExpr>(arg) &&
      (ph_ctx.access == TranslationRule::Access::kTake ||
       ph_ctx.access == TranslationRule::Access::kMove)) {
    if (auto moved = ConvertMoveConstruction(arg)) {
      return *moved;
    }
  }

  if (ph_ctx.access == TranslationRule::Access::kTake) {
    if (clang::isa<clang::MaterializeTemporaryExpr>(arg) ||
        arg->getType().isTriviallyCopyableType(ctx_)) {
      return ConvertFreshRValue(arg, arg->getType()->isIntegerType()
                                         ? ph_ctx.implicit_convert_to
                                         : std::nullopt);
    }
    return ConvertTake(arg);
  }

  if (ph_ctx.access == TranslationRule::Access::kMove) {
    if (MovesFromArg(expr, ph_ctx.arg_idx, arg)) {
      if (auto moved = ConvertMoveConstruction(arg)) {
        return *moved;
      }
    } else if (arg->isLValue()) {
      if (auto copied = ConvertCopyConstruction(arg)) {
        return *copied;
      }
    }
    return ConvertFreshRValue(arg, ph_ctx.implicit_convert_to);
  }

  return ConvertRValue(arg, ph_ctx.implicit_convert_to);
}

std::optional<std::string>
Converter::ConvertMoveConstruction(clang::Expr *arg) {
  auto *record = arg->getType()->getAsCXXRecordDecl();
  if (!record) {
    return std::nullopt;
  }
  // C++ picks the move constructor, or else the copy constructor, whose const
  // reference binds the rvalue.
  const clang::CXXConstructorDecl *picked = nullptr;
  for (auto *ctor : record->ctors()) {
    if (ctor->isDeleted()) {
      continue;
    }
    if (ctor->isMoveConstructor()) {
      picked = ctor;
      break;
    }
    if (ctor->isCopyConstructor() && ctor->getParamDecl(0)
                                         ->getType()
                                         .getNonReferenceType()
                                         .isConstQualified()) {
      picked = ctor;
    }
  }
  if (!picked) {
    return std::nullopt;
  }
  auto *ctor = const_cast<clang::CXXConstructorDecl *>(picked);
  if (arg->isLValue() && ctor->isMoveConstructor()) {
    arg = clang::ImplicitCastExpr::Create(ctx_, arg->getType(), clang::CK_NoOp,
                                          arg, nullptr, clang::VK_XValue,
                                          clang::FPOptionsOverride());
  }
  auto *init = MakeConstructExpr(ctx_, arg->getType(), ctor, arg);
  // Otherwise the construction is a bitwise move.
  if (!IsConvertibleCopyOrMoveConstructor(ctor) &&
      !Mapper::Contains(ctx_, init)) {
    return std::nullopt;
  }
  Buffer buf(*this);
  PushExprKind push(*this, ExprKind::FreshRValue);
  Convert(init);
  return std::move(buf).str();
}

// A copy of an object of a class that has no Clone, as it isn't copied bitwise.
std::optional<std::string>
Converter::ConvertCopyConstruction(clang::Expr *arg) {
  auto *record = arg->getType()->getAsCXXRecordDecl();
  if (!record || !IsUserDefinedDecl(record) ||
      !HasUserCopyConstructor(record)) {
    return std::nullopt;
  }
  bool is_const = arg->getType().isConstQualified();
  for (auto *ctor : record->ctors()) {
    if (!ctor->isDeleted() && ctor->isCopyConstructor() &&
        (!is_const || ctor->getParamDecl(0)
                          ->getType()
                          .getNonReferenceType()
                          .isConstQualified())) {
      Buffer buf(*this);
      PushExprKind push(*this, ExprKind::FreshRValue);
      Convert(MakeConstructExpr(ctx_, arg->getType().getUnqualifiedType(), ctor,
                                arg));
      return std::move(buf).str();
    }
  }
  return std::nullopt;
}

std::string Converter::ConvertBorrowMut(clang::Expr *arg) {
  return ConvertLValue(arg);
}

std::string Converter::ConvertTake(clang::Expr *arg) {
  auto lvalue = ConvertLValue(arg);
  MarkFresh();
  return std::format("std::mem::take(&mut {})", std::move(lvalue));
}

std::string Converter::ConvertCopyThroughPointer(const std::string &ptr) {
  return std::format("unsafe {{ copy_constructed({}) }}", ptr);
}

std::string Converter::ConvertCloneThroughPointer(const std::string &ptr) {
  return std::format("unsafe {{ (*{}).clone() }}", ptr);
}

std::string Converter::ConvertMappedMethodCall(
    clang::Expr *expr, const TranslationRule::MethodCallFragment &mc,
    llvm::ArrayRef<clang::TemplateArgument> bindings,
    llvm::ArrayRef<clang::Expr *> args, TempMaterializationCtx *ctx) {
  auto receiver = ConvertIRFragment(mc.receiver, bindings, expr, args, ctx);
  return receiver + ConvertIRFragment(mc.body, bindings, expr, args, ctx);
}

std::string Converter::GetMappedAsString(clang::Expr *expr, clang::Expr **args,
                                         unsigned num_args,
                                         TempMaterializationCtx *ctx) {
  auto [tgt_ir, bindings] = RuleRegistry::Search(ctx_, expr);
  if (!tgt_ir)
    return {};

  // The arguments that the rule would not evaluate once and in order are bound
  // to variables by a match. A value is bound by value, unless the rule takes a
  // pointer to it, and an object by a pointer to it. The temporaries that
  // objects are bound to live until the end of the statement, like those of
  // the C++ arguments.
  auto all_args = RuleRegistry::GetRuleArgs(ctx_, expr, args, num_args);

  // An argument that is the reference that another rule returns to its own
  // argument is that argument, after the rest of the other rule, unless the
  // rule may return a place, which can't be computed after something else.
  std::string effects;
  bool may_be_place = expr->isGLValue() && !isAddrOf() && !isVoid();
  for (size_t i = 0; !may_be_place && i < all_args.size(); ++i) {
    auto *returned = RuleRegistry::GetReturnedArg(ctx_, all_args[i]);
    if (!returned || returned->HasSideEffects(ctx_) ||
        llvm::any_of(all_args, [&](clang::Expr *arg) {
          return arg != all_args[i] && arg->HasSideEffects(ctx_);
        })) {
      continue;
    }
    PushExprKind push(*this, ExprKind::Void);
    effects += ToString(all_args[i]) + token::kSemiColon;
    all_args[i] = returned;
  }

  bool temporaries_in_place = tgt_ir->isFlatExpression();
  ScopedValue in_place(rule_temporaries_in_place_, temporaries_in_place);
  auto bind = tgt_ir->argsToBind(ctx_, expr, all_args, temporaries_in_place);
  auto *operand = tgt_ir->refExprOperand();
  auto effect = tgt_ir->refExprEffect();
  auto setup = tgt_ir->refExprSetup();
  // The C++ expression is a reference to the argument, or an element of it.
  auto *base = expr->isGLValue() ? tgt_ir->refExprBase() : nullptr;
  bool discards_ref = DiscardsRef(expr, *tgt_ir);

  // The temporaries of an argument that a pointer is returned to live as long
  // as the binding.
  if (base && !discards_ref && all_args[base->n]->HasSideEffects(ctx_) &&
      ReturnsPointerToArg(all_args[base->n])) {
    bind[base->n] = true;
  }
  BindPlacesBeforeBorrows(expr, *tgt_ir, all_args, bind);
  // A coroutine isn't suspended in a closure that borrows an object.
  bool suspends = false;
  for (auto i = all_args.size(); i-- > 0;) {
    suspends |= MaySuspend(all_args[i]);
    bind[i] = bind[i] || (suspends && all_args[i]->HasSideEffects(ctx_));
  }
  // The assigned value is evaluated before the object.
  auto *op = clang::dyn_cast<clang::CXXOperatorCallExpr>(expr);
  bool value_first = op && op->isAssignmentOp() && all_args.size() == 2 &&
                     EvaluatesValueFirst(all_args[0], all_args[1]);
  if (value_first) {
    bind[1] = true;
  }
  auto first = ArgsToEvaluateFirst(expr, *tgt_ir, all_args, bind);
  std::vector<std::string> values, names;
  bool all_by_value = true;

  // Bindings in a global initializer are local to the expansion too.
  clang::DeclContext *binding_context = curr_function_;
  if (!binding_context) {
    auto unused_bind = bind;
    TranslationRule::AnyFragment(tgt_ir->body, [&](const auto &frag) {
      if (auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(&frag);
          ph && ph->n < unused_bind.size()) {
        unused_bind[ph->n] = false;
      }
      return false;
    });
    if (llvm::is_contained(unused_bind, true)) {
      binding_context = clang::BlockDecl::Create(
          ctx_, ctx_.getTranslationUnitDecl(), expr->getExprLoc());
    }
  }

  for (size_t n = 0; binding_context && n < all_args.size(); ++n) {
    auto i = value_first ? 1 - n : n;
    if (!bind[i] && !first[i]) {
      continue;
    }

    // The rule takes the value of a transparent union.
    auto *arg = IgnoreTransparentUnion(all_args[i]);
    auto type = arg->getType();
    bool by_value = (arg->isPRValue() || first[i]) &&
                    !tgt_ir->takesAddress(ctx_, expr, i, arg);
    all_by_value &= by_value;
    if (!by_value && arg->isPRValue()) {
      arg = new (ctx_) clang::MaterializeTemporaryExpr(type, arg, false);
    }

    // A temporary is of the type of the parameter.
    std::optional<clang::QualType> convert_to;
    if (clang::isa<clang::MaterializeTemporaryExpr>(arg->IgnoreImpCasts())) {
      convert_to = GetParamImplicitConvertTarget(expr, i);
      type = convert_to.value_or(type);
    } else if (auto param = GetParamImplicitConvertTarget(expr, i);
               by_value && param && ctx_.hasSameUnqualifiedType(*param, type)) {
      // So is a value, whose Rust type may differ, e.g., size_t * and
      // unsigned long *.
      type = param->getUnqualifiedType();
    }

    auto var_type = by_value ? type : ctx_.getLValueReferenceType(type);
    auto loc = arg->getExprLoc();
    auto *var = clang::VarDecl::Create(
        ctx_, binding_context, loc, loc, &ctx_.Idents.get(NewTempName()),
        var_type, ctx_.getTrivialTypeSourceInfo(var_type, loc), clang::SC_None);
    bound_vars_[var] = {
        .by_value = by_value,
        .moved = first[i] && UsedOnce(*tgt_ir, i),
    };

    // The temporaries of a value, e.g., borrows, end with its block. The
    // value is of the type of the variable, which may differ in Rust from the
    // one of the translated argument, e.g., size_t and unsigned long for
    // std::move(x).
    if (by_value) {
      ScopedValue inline_args(inline_temporaries_, true);
      ScopedValue outlive(temporaries_outlive_block_,
                          temporaries_outlive_block_ || MayReferToObject(type));
      values.push_back(
          std::format("{{ {} }}", ConvertFreshRValue(arg, var_type)));
    } else {
      std::string ptr;
      {
        PushExprKind push(*this, ExprKind::Object);
        // The match owns the pointer, so a pointer variable is copied.
        ptr = MakeFresh(ConvertPointerReceiver(
            arg, ToString(ctx_.getPointerType(type)), convert_to));
      }
      if (NeedsImplicitPointeeCast(*this, arg, var_type)) {
        PushExprKind push(*this, ExprKind::AddrOf);
        ptr = ConvertPointeeCast(std::move(ptr), arg, var_type);
      }
      values.push_back(std::move(ptr));
    }

    names.push_back((by_value ? "mut " : "") + GetNamedDeclAsString(var));

    all_args[i] = clang::DeclRefExpr::Create(ctx_, {}, {}, var, false, loc,
                                             type, clang::VK_LValue);
    if (by_value && !type->isRecordType()) {
      all_args[i] = clang::ImplicitCastExpr::Create(
          ctx_, type, clang::CK_LValueToRValue, all_args[i], nullptr,
          clang::VK_PRValue, clang::FPOptionsOverride());
    }

    // The variable is passed instead of a temporary.
    if (ctx && i >= HasReceiver(expr)) {
      ctx->materialized_args[i - HasReceiver(expr)].reset();
    }
  }

  auto saved_borrows = std::exchange(mut_borrows_, {});
  auto saved_borrowed_args = std::exchange(borrowed_args_, {});
  auto outer_borrows = std::exchange(borrows_, false);
  BorrowArgsForCall(expr, *tgt_ir, all_args);

  bool place = false;
  // The statements of the rule are in the block that binds the values, if
  // they are bound by lets.
  bool let_block = !values.empty() && all_by_value && mut_borrows_.empty();
  std::string result;
  if (discards_ref) {
    // The reference to the argument is not used.
    result =
        ConvertRuleStatements(*tgt_ir, effect, bindings, expr, all_args, ctx);
    if (!let_block) {
      result = '{' + result + '}';
    }
  } else if (base && ReturnsPointerToArg(all_args[base->n])) {
    auto str =
        ConvertRuleStatements(*tgt_ir, effect, bindings, expr, all_args, ctx) +
        ConvertIRFragment(setup, bindings, expr, all_args, ctx);

    std::string index;
    if (operand->size() > 1) {
      index = ConvertIRFragment(llvm::ArrayRef(*operand).drop_front(), bindings,
                                expr, all_args, ctx);
      index = index.substr(1, index.size() - 2);
    }

    result = str + ConvertPointerToArg(all_args[base->n], index);
    if (!str.empty() && !let_block) {
      result = '{' + result + '}';
    }
  } else if (base && isAddrOf()) {
    // A pointer to the place is a raw one.
    auto &prefix = std::get<std::unique_ptr<TranslationRule::RefExprFragment>>(
                       tgt_ir->body.back())
                       ->prefix;
    result = std::format(
        "{}{}{} {}",
        ConvertRuleStatements(*tgt_ir, effect, bindings, expr, all_args, ctx),
        ConvertIRFragment(setup, bindings, expr, all_args, ctx),
        prefix == "&mut" ? "&raw mut"
        : prefix == "&"  ? "&raw const"
                         : prefix,
        ConvertIRFragment(*operand, bindings, expr, all_args, ctx));
    if (!effect.empty() || !setup.empty()) {
      result = '{' + result + '}';
    }
  } else {
    place = operand && !isAddrOf() && !isVoid();
    auto body = llvm::ArrayRef(tgt_ir->body);
    if (place && values.empty() && effect.empty() && setup.empty()) {
      result = ConvertIRFragment(*operand, bindings, expr, all_args, ctx);
    } else {
      auto statements = operand ? effect : body;
      result = ConvertRuleStatements(*tgt_ir, statements, bindings, expr,
                                     all_args, ctx) +
               ConvertIRFragment(body.drop_front(statements.size()), bindings,
                                 expr, all_args, ctx);
    }
    if (tgt_ir->multi_statement &&
        (!let_block || place || tgt_ir->returnsMarker(ctx_, expr))) {
      result = '{' + result + '}';
    }
    if (tgt_ir->returnsMarker(ctx_, expr)) {
      result = GetReferredObjectPointer(
          std::format("({})", result),
          ctx_.getLValueReferenceType(expr->getType()));
    }
  }

  // The arguments borrowed through pointers are borrowed for the whole call.
  // The borrows made while converting the rule wrap its statements too, which
  // weren't put in a block if they were to be in the block of the lets.
  if (let_block && !mut_borrows_.empty()) {
    result = '{' + result + '}';
  }
  for (auto &[place, name] : std::ranges::reverse_view(mut_borrows_)) {
    result = std::format("{}.with_mut(|{}| {})", place, name, result);
  }
  mut_borrows_ = std::move(saved_borrows);
  borrowed_args_ = std::move(saved_borrowed_args);

  // A pointer that the rule returns doesn't need the borrows of its arguments,
  // e.g., of the map that std::map::operator[] inserts into, which end with
  // the block, unless it may point to a temporary, which would end too.
  if (borrows_ && tgt_ir->returnsPointer(ctx_, expr) &&
      llvm::none_of(all_args,
                    [&](clang::Expr *arg) { return CreatesTemporary(arg); })) {
    // The object that holds a pointer that the rule returns as it is may be
    // borrowed.
    if (tgt_ir->body.size() == 1 &&
        std::holds_alternative<TranslationRule::PlaceholderFragment>(
            tgt_ir->body.front())) {
      result = MakeFresh(std::move(result));
    }
    result = std::format("({{ {} }})", result);
    borrows_ = false;
  }
  borrows_ |= outer_borrows;

  // The values, whose temporaries end with them, are bound by lets, unless
  // the call is a place in one of them. Pointers to objects are bound by a
  // match, which keeps their temporaries until the end of the statement.
  if (!values.empty() && all_by_value && !place) {
    std::string lets;
    for (size_t i = 0; i < values.size(); ++i) {
      lets += std::format("let {} = {};", names[i], values[i]);
    }
    result = std::format("{{ {} {} }}", lets, result);
  } else if (!values.empty()) {
    result =
        std::format("match ({},) {{ ({},) => {{ {} }} }}",
                    llvm::join(values, ", "), llvm::join(names, ", "), result);
  }

  // A place is reached through a reference to it, out of the match or the
  // block that computes it, so that it can be assigned.
  if (place) {
    result = !values.empty() || !effect.empty() || !setup.empty()
                 ? std::format("(*{})", result)
                 : std::format("({})", result);
    if (auto wrap = std::exchange(autoref_mut_, std::nullopt)) {
      result = std::format("({} {})", *wrap ? "&mut" : "&", result);
    }
  }

  returned_place_ = place && base;

  if (!effects.empty()) {
    result = std::format("{{ {} {} }}", effects, result);
  }
  if (auto referred = RuleRegistry::GetReferenceReturnedByReference(expr);
      !referred.isNull() && IsReferenceToObject(referred) &&
      tgt_ir->returnsPointer(ctx_, expr)) {
    result = CollapseReference(result, referred, place);
  }
  return result;
}

std::string Converter::CollapseReference(std::string_view result,
                                         clang::QualType referred,
                                         bool is_place) {
  auto type = ToString(ctx_.getPointerType(referred->getPointeeType()));
  if (is_place) {
    return std::format("(*(({}).as_ptr() as {}))", result, type);
  }
  return std::format("((*({})).as_ptr() as {})", result, type);
}

bool Converter::UsedOnce(const TranslationRule::ExprRule &rule, unsigned n) {
  unsigned uses = 0;
  TranslationRule::AnyFragment(rule.body, [&](const auto &frag) {
    auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(&frag);
    if (ph && ph->n == n) {
      uses += ph->conditional ? 2 : 1;
    }
    return false;
  });
  return uses == 1;
}

// Whether a rule only reads an object, so that it may be a copy.
bool Converter::CopiesReadObject(const clang::Expr *expr,
                                 const TranslationRule::ExprRule &rule,
                                 unsigned n) {
  auto *arg = rule.refExprBase();
  if ((arg && arg->n == n) || RuleRegistry::ParamIsPointer(ctx_, expr, n) ||
      (!arg && expr->isGLValue())) {
    return false;
  }
  bool only_read = true;
  TranslationRule::AnyFragment(rule.body, [&](const auto &frag) {
    auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(&frag);
    only_read &=
        !ph || ph->n != n || ph->access == TranslationRule::Access::kBorrow;
    return !only_read;
  });
  return only_read;
}

bool Converter::ModifiesArg(const TranslationRule::ExprRule &rule, unsigned n) {
  return TranslationRule::AnyFragment(rule.body, [&](const auto &frag) {
    auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(&frag);
    return ph && ph->n == n &&
           ph->access == TranslationRule::Access::kBorrowMut;
  });
}

bool Converter::MayModifyReadObject(const clang::Expr *modified,
                                    const clang::Expr *read) {
  return MayOverlapInObject(ctx_, modified, read);
}

std::vector<bool> Converter::ArgsToEvaluateFirst(
    clang::Expr *expr, const TranslationRule::ExprRule &rule,
    llvm::ArrayRef<clang::Expr *> args, const std::vector<bool> &bind) {
  auto any_var = [](const clang::VarDecl *) { return true; };
  auto pointed_to = [this](const clang::VarDecl *var) {
    return MayBePointedTo(var);
  };
  std::vector<bool> first(args.size());
  auto num_args = std::min(args.size(), rule.params.size());
  auto assigned = rule.assignedParam();
  // An object that is only read is copied if it may be the one modified.
  for (size_t i = 0; i < num_args; ++i) {
    if (i == assigned || !ModifiesArg(rule, i)) {
      continue;
    }
    auto *modified = args[i];
    if (modified->getType()->isPointerType()) {
      modified = MakeDeref(ctx_, modified);
    }
    for (size_t j = 0; j < num_args; ++j) {
      first[j] = first[j] || (j != i && args[j]->getType()->isRecordType() &&
                              args[j]->isLValue() &&
                              (IsPlaceInObject(ctx_, args[j]) ||
                               !MayHaveSideEffects(ctx_, args[j])) &&
                              CopiesReadObject(expr, rule, j) &&
                              MayModifyReadObject(modified, args[j]));
    }
  }
  for (size_t i = 0; i < num_args; ++i) {
    // The assigned value is computed before the object is borrowed.
    if (i == assigned) {
      continue;
    }
    auto *place = args[i];
    bool borrows = RuleRegistry::BorrowsArg(ctx_, expr, i);
    if ((!borrows && (rule.params[i].accepts_pointer ||
                      !rule.params[i].type.starts_with('&'))) ||
        place->HasSideEffects(ctx_)) {
      continue;
    }
    // The receiver of a call through a pointer is the object it points to.
    if (place->getType()->isPointerType()) {
      place = MakeDeref(ctx_, place);
    }
    // Those that the body evaluates after a statement that modifies the object.
    std::vector<bool> late(args.size());
    bool modifies = false, modified = false;
    TranslationRule::AnyFragment(rule.body, [&](const auto &frag) {
      if (auto *ph = std::get_if<TranslationRule::PlaceholderFragment>(&frag)) {
        if (ph->n < late.size()) {
          late[ph->n] = late[ph->n] || modified;
        }
        modifies |=
            ph->n == i && ph->access == TranslationRule::Access::kBorrowMut;
      } else if (auto *text =
                     std::get_if<TranslationRule::TextFragment>(&frag)) {
        modified |= modifies && text->text.contains(';');
      }
      return false;
    });
    bool conflicts = false;
    for (auto j = num_args; j-- > 0;) {
      // An object that the rule refers to can't be evaluated into a copy.
      if (j == i || bind[j] || args[j]->getType()->isRecordType() ||
          (args[j]->isGLValue() && rule.takesAddress(ctx_, expr, j, args[j]))) {
        continue;
      }
      // Those that the body reads after it modifies the object, or that may
      // access the object, or in refcount its whole Value, while it is
      // borrowed. A local variable stays borrowed mutably.
      bool same_var = ReferToCommonVar(args[j], place);
      bool conflict =
          (borrows && same_var) ||
          (late[j] && MayAccessSameValue(ctx_, args[j], place, any_var)) ||
          (MayHaveSideEffects(ctx_, args[j]) &&
           (same_var || MayAccessSameValue(ctx_, args[j], place, pointed_to)));
      // Those evaluated before a conflicting argument stay in order.
      conflicts |= conflict;
      first[j] =
          first[j] || conflict || (conflicts && args[j]->HasSideEffects(ctx_));
    }
  }
  return first;
}

std::string Converter::GetCvObjectAsString(clang::QualType object) {
  auto spelling = GetUnboxedTypeAsString(object.getUnqualifiedType());
  if (object.isVolatileQualified()) {
    spelling = std::format("Volatile<{}>", spelling);
  }
  if (object.isConstQualified()) {
    spelling = std::format("Const<{}>", spelling);
  }
  return spelling;
}

std::string Converter::GetReferenceMarkerAsString(clang::QualType type) {
  return std::format("{}<{}>",
                     GetReferenceMarker(type->isRValueReferenceType()),
                     GetCvObjectAsString(type->getPointeeType()));
}

const char *Converter::GetReferenceMarker(bool is_rvalue) const {
  return is_rvalue ? "RvalueRef" : "LvalueRef";
}

const char *Converter::GetParameterObjectMarker() const {
  return "ParameterObject";
}

std::string Converter::GetParameterObjectType(clang::QualType type) {
  return std::format("{}<{}>", GetParameterObjectMarker(),
                     GetUnboxedTypeAsString(type.getUnqualifiedType()));
}

std::string Converter::GetConstructorArgType(const clang::ParmVarDecl *param) {
  ScopedValue in_formals(in_function_formals_, true);
  auto type = param->getType();
  if (UsesReturnSlot(type)) {
    return GetParameterObjectType(type);
  }
  if (IsReferenceToObject(type)) {
    return GetReferenceMarkerAsString(type);
  }
  return GetParamTypeAsString(param);
}

std::string Converter::GetParamTypeAsString(const clang::ParmVarDecl *param) {
  return ToString(GetConvertedVarType(param));
}

bool Converter::ReturnsPointerToArg(clang::Expr *) { return false; }

std::string Converter::ConvertPointerToArg(clang::Expr *, std::string_view) {
  llvm_unreachable("the reference to the argument is a place");
}

std::string Converter::ConvertRuleStatements(
    const TranslationRule::ExprRule &rule,
    llvm::ArrayRef<TranslationRule::BodyFragment> statements,
    llvm::ArrayRef<clang::TemplateArgument> bindings, clang::Expr *expr,
    llvm::ArrayRef<clang::Expr *> args, TempMaterializationCtx *ctx) {
  auto assigned = rule.assignedParam();
  if (!assigned) {
    return ConvertIRFragment(statements, bindings, expr, args, ctx);
  }
  auto value =
      ConvertIRFragment(statements.drop_front(), bindings, expr, args, ctx)
          .substr(TranslationRule::kAssignment.size());
  bool is_statement = value.ends_with(';');
  if (is_statement) {
    value.pop_back();
  }
  // The borrows of the value end before the object is borrowed.
  if (borrows_) {
    value = std::format("{{ {} }}", value);
    borrows_ = false;
  }
  auto *lhs = args[*assigned];
  if (lhs->getType()->isPointerType()) {
    lhs = MakeDeref(ctx_, lhs);
  }
  Buffer buf(*this);
  EmitSetOrAssign(lhs, value);
  if (is_statement) {
    StrCat(token::kSemiColon);
  }
  return std::move(buf).str();
}

std::string Converter::ConvertIRFragment(
    llvm::ArrayRef<TranslationRule::BodyFragment> fragments,
    llvm::ArrayRef<clang::TemplateArgument> bindings, clang::Expr *expr,
    llvm::ArrayRef<clang::Expr *> all_args, TempMaterializationCtx *ctx) {
  using namespace TranslationRule;

  std::string result;
  for (auto &frag : fragments) {
    if (auto *t = std::get_if<TextFragment>(&frag)) {
      result += t->text;
    } else if (auto *g = std::get_if<GenericFragment>(&frag)) {
      if (g->n <= bindings.size() && !bindings[g->n - 1].isNull()) {
        result += GetTemplateArgumentAsString(bindings[g->n - 1]);
      } else {
        assert(expr && "unbound generic outside an expression rule");
        result += GetTemplateArgumentAsString(clang::TemplateArgument(
            RuleRegistry::GetGenericType(ctx_, expr, g->n)));
      }
    } else if (auto *ph = std::get_if<PlaceholderFragment>(&frag)) {
      assert(expr && "placeholder outside an expression rule");
      auto arg_idx = ph->n;
      if (arg_idx >= RuleRegistry::GetExprRule(ctx_, expr)->params.size()) {
        result += ConvertForwardedArgs(expr, all_args, arg_idx);
        continue;
      }
      assert(arg_idx < all_args.size());
      auto *arg = all_args[arg_idx];
      // The argument is borrowed for the whole call.
      if (auto it = borrowed_args_.find(arg); it != borrowed_args_.end()) {
        result += ph->by_ref ? it->second : std::format("(*{})", it->second);
        MarkNotFresh();
        continue;
      }
      bool is_receiver = HasReceiver(expr) && arg_idx == 0;
      bool cpp_ptr = arg->getType()->isPointerType();
      bool is_cpp_ptr =
          cpp_ptr && RuleRegistry::ParamTakesPointerValue(expr, arg_idx);

      // The object is passed as a pointer only where its reference is used, not
      // where the rule returns it.
      bool passes_pointer =
          RuleRegistry::ParamIsPointer(ctx_, expr, arg_idx) &&
          (ph->by_ref || !RuleRegistry::GetExprRule(ctx_, expr)
                              ->params[arg_idx]
                              .accepts_pointer);

      PlaceholderCtx ph_ctx{
          .arg_idx = arg_idx,
          .implicit_convert_to = GetParamImplicitConvertTarget(expr, arg_idx),
          .materialize_ctx = ctx,
          .conditional = ph->conditional,
          .materialize_idx =
              is_receiver ? -1 : ((int)arg_idx - HasReceiver(expr)),
          .access = ph->access,
          .is_receiver = is_receiver,
          .is_cpp_ptr = is_cpp_ptr,
          // Whatever its spelling, a pointer in C++ is converted as one.
          .maps_to_rust_ptr =
              !cpp_ptr &&
              !RuleRegistry::ParamRefersToAnyObject(expr, arg_idx) &&
              RuleRegistry::MapsToPointer(
                  ctx_, arg->IgnoreParenNoopCasts(ctx_)->getType()),
          .declared_in_rule_as_rust_ptr = passes_pointer,
          .is_index_base = ph->is_index_base,
          .by_ref = ph->by_ref,
      };
      // A value is read in a block, which ends its borrows before the rule
      // accesses what they borrow, unless it may point to a temporary, which
      // would end too. A block would copy the place that the rule modifies.
      auto outer_borrows = std::exchange(borrows_, false);
      auto value = ConvertPlaceholder(expr, arg, ph_ctx);
      if (borrows_ && isFresh() && (passes_pointer || !ph_ctx.needs_lvalue()) &&
          !CreatesTemporary(arg)) {
        value = std::format("{{ {} }}", value);
        borrows_ = false;
      }
      borrows_ |= outer_borrows;
      if (auto cast = GetWordCast(expr, arg_idx); !cast.empty()) {
        value = std::format("({} as {})", value, cast);
      }
      if (auto marker =
              RuleRegistry::GetParamReferenceMarker(ctx_, expr, arg_idx);
          marker && passes_pointer) {
        value = std::format("({}).{}()", value,
                            TranslationRule::GetBindMethod(*marker));
      } else if (RuleRegistry::ParamIsParameterObject(ctx_, expr, arg_idx)) {
        value = std::format("({}).bind_parameter_object()", value);
      } else {
        if (ph->by_ref && !passes_pointer) {
          bool is_mut = ph->access == TranslationRule::Access::kBorrowMut;
          if (is_mut && !mut_borrows_.empty() &&
              value == std::format("(*{})", mut_borrows_.back().second)) {
            // The borrow made for the call is a reference already.
            result += mut_borrows_.back().second;
            continue;
          }
          value = (is_mut ? "&mut " : "&") + value;
        }
        value = std::format("({})", value);
      }
      result += value;
    } else if (std::get_if<TranslationRule::VaArgsFragment>(&frag)) {
      assert(expr && "variadic arguments outside an expression rule");
      result += ConvertVariadicTail(expr, all_args);
    } else if (std::get_if<TranslationRule::RetFragment>(&frag)) {
      assert(expr && in_place_.expr == expr &&
             "ret outside the storage of the result");
      result += std::format("({})", in_place_.receiver);
    } else if (auto *mc =
                   std::get_if<std::unique_ptr<MethodCallFragment>>(&frag)) {
      result += ConvertMappedMethodCall(expr, **mc, bindings, all_args, ctx);
    } else if (auto *re =
                   std::get_if<std::unique_ptr<RefExprFragment>>(&frag)) {
      result += ConvertIRFragment((*re)->setup, bindings, expr, all_args, ctx) +
                (*re)->prefix + ' ' +
                ConvertIRFragment((*re)->inner, bindings, expr, all_args, ctx);
    } else if (auto *call =
                   std::get_if<std::unique_ptr<GenericCallFragment>>(&frag)) {
      result += ConvertGenericCall(**call, bindings, expr, all_args, ctx);
    }
  }

  return result;
}

std::string Converter::ConvertGenericCall(
    const TranslationRule::GenericCallFragment &call,
    llvm::ArrayRef<clang::TemplateArgument> bindings, clang::Expr *expr,
    llvm::ArrayRef<clang::Expr *> args, TempMaterializationCtx *ctx) {
  std::vector<std::string> call_args;
  for (const auto &arg : call.args) {
    call_args.push_back(ConvertIRFragment(arg, bindings, expr, args, ctx));
  }
  clang::QualType type;
  if (call.generic <= bindings.size() &&
      bindings[call.generic - 1].getKind() == clang::TemplateArgument::Type) {
    type = bindings[call.generic - 1].getAsType();
  } else {
    assert(expr && "unbound generic outside an expression rule");
    type = RuleRegistry::GetGenericType(ctx_, expr, call.generic);
  }
  if (call.method == "default_constructed") {
    assert(call_args.empty() && "default_constructed takes no arguments");
    auto *cxx = type->getAsCXXRecordDecl();
    if (!cxx || cxx->isUnion() || !IsUserDefinedDecl(cxx) ||
        cxx->hasTrivialDefaultConstructor()) {
      return GetUnboxedDefaultAsString(type);
    }
  }

  return std::format("<{}{}>::{}({})", GetUnboxedTypeAsString(type),
                     GetRequirementTrait(call, expr), call.method,
                     llvm::join(call_args, ", "));
}

std::string
Converter::GetRequirementTrait(const TranslationRule::GenericCallFragment &call,
                               const clang::Expr *expr) {
  const auto *rule = expr ? RuleRegistry::GetExprRule(ctx_, expr) : nullptr;
  if (!rule) {
    return {};
  }
  for (const auto &bound : rule->bounds) {
    auto *requirement = RuleRegistry::GetRequirement(ctx_, bound.trait_name);
    if (bound.self.kind != TranslationRule::BoundArg::Kind::kGeneric ||
        bound.self.generic != call.generic || !requirement ||
        requirement->lookup(&ctx_.Idents.get(call.method)).empty()) {
      continue;
    }
    if (bound.types.empty()) {
      return " as " + bound.trait_name;
    }
    std::vector<std::string> inferred(bound.types.size(), "_");
    return std::format(" as {}<{}>", bound.trait_name,
                       llvm::join(inferred, ", "));
  }
  return {};
}

std::string Converter::DerefPtrExpr(std::string_view ptr_expr,
                                    clang::QualType pointee_type) {
  return std::format("({}{})", GetPointerDerefPrefix(pointee_type), ptr_expr);
}

std::string Converter::AssignPtrExpr(
    std::string_view ptr, clang::QualType type,
    llvm::function_ref<std::string(std::string_view)> value) {
  return std::format("{}.write({})", ptr, value(DerefPtrExpr(ptr, type)));
}

std::string
Converter::ConvertVariadicTail(clang::Expr *expr,
                               llvm::ArrayRef<clang::Expr *> all_args) {
  const auto *tgt_ir = RuleRegistry::GetExprRule(ctx_, expr);
  unsigned fixed = tgt_ir ? tgt_ir->params.size() : 0;

  Buffer buf(*this);
  StrCat("Box::<[VaArg]>::from([");
  EmitVariadicArgs(all_args.drop_front(fixed),
                   /*into_va_arg=*/true);
  StrCat("])");
  return std::move(buf).str();
}

std::string Converter::ConvertForwardedArgs(
    clang::Expr *expr, llvm::ArrayRef<clang::Expr *> all_args, unsigned first) {
  ScopedValue inline_args(inline_temporaries_, rule_temporaries_in_place_);
  auto *impl = RuleRegistry::GetForwardedTo(*requirements_, expr);
  assert(impl && "arguments forwarded to no impl");
  if (auto *object = RuleRegistry::BuildForwardedObject(
          ctx_, *impl, expr, all_args.drop_front(first))) {
    return ConvertArg(expr, [&] {
      PushExprKind push(*this, ExprKind::RValue);
      ConvertInit(impl->types.front().getCanonicalType(), object);
    });
  }
  forwarded_to_.insert(impl);
  std::string tuple = "(";
  for (unsigned i = first; i < all_args.size(); ++i) {
    auto type = *GetParamType(expr, i);
    auto arg = ConvertArg(expr, [&] {
      if (type->isReferenceType() && type->getPointeeType()->isArrayType()) {
        // A reference doesn't coerce to a pointer in a tuple.
        PushExprKind push(*this, ExprKind::Object);
        StrCat(ConvertPointerReceiver(
            all_args[i], GetRequirementArgAsString(type), std::nullopt));
      } else {
        ConvertVarInit(type, all_args[i]);
      }
    });
    if (IsReferenceToObject(type)) {
      arg =
          std::format("<{}>::bind({})", GetReferenceMarkerAsString(type), arg);
    }
    tuple += arg + ',';
  }
  return tuple + GetOverloadTag(*impl) + ')';
}

void Converter::ConvertInit(clang::QualType type, clang::Expr *init) {
  if (auto *ctor =
          clang::dyn_cast<clang::CXXConstructExpr>(init->IgnoreImplicit())) {
    ConvertConstructedValue(type, ctor);
    return;
  }
  Convert(init, type);
}

std::string Converter::AccessLValueObject(clang::MemberExpr *member) {
  auto *object = member->getBase();
  auto type = object->getType();
  if (type->isPointerType() ||
      (IsReferenceType(object) && clang::isa<clang::CallExpr>(object))) {
    return std::format("({}{})", GetPointerDerefPrefix(type->getPointeeType()),
                       ToString(object));
  }
  return ToString(object);
}

bool Converter::isLValue() const {
  return curr_expr_kind_.empty() || curr_expr_kind_.back() == ExprKind::LValue;
}

bool Converter::isRValue() const {
  return curr_expr_kind_.empty() ||
         curr_expr_kind_.back() == ExprKind::RValue || isFreshRValue();
}

bool Converter::isFreshRValue() const {
  return !curr_expr_kind_.empty() &&
         curr_expr_kind_.back() == ExprKind::FreshRValue;
}

bool Converter::isXValue() const {
  return !curr_expr_kind_.empty() && curr_expr_kind_.back() == ExprKind::XValue;
}

bool Converter::isAddrOf() const {
  return !curr_expr_kind_.empty() &&
         (curr_expr_kind_.back() == ExprKind::AddrOf ||
          curr_expr_kind_.back() == ExprKind::Object);
}

bool Converter::isObject() const {
  return !curr_expr_kind_.empty() && curr_expr_kind_.back() == ExprKind::Object;
}

bool Converter::DiscardsRef(const clang::Expr *expr,
                            const TranslationRule::ExprRule &rule) const {
  return expr->isGLValue() && isVoid() && rule.refExprDiscardable();
}

bool Converter::isVoid() const {
  return curr_expr_kind_.empty() || curr_expr_kind_.back() == ExprKind::Void;
}

bool Converter::isCallee() const {
  return !curr_expr_kind_.empty() && curr_expr_kind_.back() == ExprKind::Callee;
}

bool Converter::ShouldReplaceWithMappedBody(
    const clang::ValueDecl *decl) const {
  return !clang::isa<clang::FunctionDecl>(decl) || !isAddrOf();
}

void Converter::EmitFresh(std::string_view str) {
  StrCat(str);
  MarkFresh();
}

void Converter::SetValueFreshness(clang::QualType type) {
  if (TypeIsCopyable(type)) {
    MarkRead();
  } else {
    MarkNotFresh();
  }
}

Converter::PushExprKind::PushExprKind(Converter &c, ExprKind k, bool enabled,
                                      const char *file, int line)
    : c(c), pushed(enabled) {
  if (pushed) {
    c.curr_expr_kind_.push_back(k);
  }

  // In the order of ExprKind.
  static constexpr const char *kNames[] = {
      "Callee", "LValue", "RValue", "FreshRValue",
      "XValue", "AddrOf", "Object", "Void",
  };
  log() << "PushExprKind " << file << ':' << line << " [";
  for (auto kind : c.curr_expr_kind_) {
    log() << kNames[static_cast<unsigned>(kind)] << ", ";
  }
  log() << "]\n";
}

void Converter::ConvertConstructedValue(clang::QualType type,
                                        clang::CXXConstructExpr *ctor) {
  ConvertVarInit(type, ctor);
}

const char *Converter::GetPointerDerefPrefix(clang::QualType pointee_type) {
  return token::kStar;
}

} // namespace cpp2rust
