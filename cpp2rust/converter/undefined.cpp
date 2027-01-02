// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The functions and variables that the program declares and uses, but that none
// of its files defines. A linker only needs the ones that code that it keeps
// refers to, which doesn't include an inline function that isn't called.

#include <clang/AST/RecursiveASTVisitor.h>
#include <llvm/ADT/StringExtras.h>
#include <llvm/Support/raw_ostream.h>

#include <format>
#include <string>
#include <string_view>
#include <unordered_set>

#include "converter/converter.h"
#include "converter/converter_lib.h"
#include "converter/lex.h"

namespace cpp2rust {
namespace {
// Finds the declarations that evaluated code refers to.
class ReferenceCollector
    : public clang::RecursiveASTVisitor<ReferenceCollector> {
public:
  explicit ReferenceCollector(
      llvm::SetVector<const clang::ValueDecl *> &references)
      : references_(references) {}

  bool shouldVisitImplicitCode() const { return true; }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    return Add(expr->getDecl());
  }
  bool VisitMemberExpr(clang::MemberExpr *expr) {
    return Add(expr->getMemberDecl());
  }
  bool VisitCXXConstructExpr(clang::CXXConstructExpr *expr) {
    return Add(expr->getConstructor());
  }

  bool TraverseTypeLoc(clang::TypeLoc, bool = true) { return true; }
  bool TraverseUnaryExprOrTypeTraitExpr(clang::UnaryExprOrTypeTraitExpr *) {
    return true;
  }
  bool TraverseCXXNoexceptExpr(clang::CXXNoexceptExpr *) { return true; }
  bool TraverseRequiresExpr(clang::RequiresExpr *) { return true; }

private:
  bool Add(const clang::ValueDecl *decl) {
    references_.insert(clang::cast<clang::ValueDecl>(decl->getCanonicalDecl()));
    return true;
  }

  llvm::SetVector<const clang::ValueDecl *> &references_;
};

bool IsUndefinedFunction(const clang::FunctionDecl *function) {
  if (function->isDefined() || function->isDeleted() ||
      function->isDefaulted() || function->isImplicit() ||
      function->getBuiltinID() || function->isDependentContext() ||
      function->isMain()) {
    return false;
  }
  auto *pattern = function->getTemplateInstantiationPattern();
  return !pattern || !pattern->isDefined();
}
} // namespace

void Converter::NoteReferences(clang::Stmt *stmt) {
  ReferenceCollector(references_).TraverseStmt(stmt);
}

void Converter::NoteReference(const clang::FunctionDecl *function) {
  if (!function->isDefined()) {
    references_.insert(function->getCanonicalDecl());
  }
}

void Converter::NoteDefinition(std::string name) {
  if (!is_undefined_) {
    defined_names_.insert(std::move(name));
  }
}

void Converter::DeclareUndefined() {
  // Converting a declaration may note others.
  for (size_t i = 0; i < references_.size(); ++i) {
    auto *decl = references_[i];
    auto *constant = clang::dyn_cast<clang::VarDecl>(decl);
    if (constant && !library_constants_.contains(constant)) {
      constant = nullptr;
    }
    if (!constant && !IsUserDefinedDecl(decl)) {
      continue;
    }
    Undefined undefined;
    std::string key;
    Buffer buf(*this);
    if (auto *function = clang::dyn_cast<clang::FunctionDecl>(decl)) {
      auto *method = clang::dyn_cast<clang::CXXMethodDecl>(function);
      if (!IsUndefinedFunction(function) || IsForeignFunction(function) ||
          (method && (method->isPureVirtual() || GetMethodTrait(method) ||
                      clang::isa<clang::CXXDestructorDecl>(method)))) {
        continue;
      }
      key = ConvertUndefinedFunction(
          const_cast<clang::FunctionDecl *>(function), undefined.name);
    } else if (constant) {
      undefined.name = key = GetNamedDeclAsString(constant);
      undefined.is_library_constant = true;
      ScopedValue push(is_undefined_, true);
      VisitVarDecl(const_cast<clang::VarDecl *>(constant));
    } else if (auto *var = clang::dyn_cast<clang::VarDecl>(decl);
               var && IsGlobalVar(var) &&
               var->hasDefinition(ctx_) == clang::VarDecl::DeclarationOnly &&
               !var->getType()->isIncompleteType() &&
               !var->getType()->isReferenceType()) {
      undefined.name = key = GetNamedDeclAsString(var);
      // Its value is zero.
      auto *definition = clang::VarDecl::Create(
          ctx_, const_cast<clang::DeclContext *>(var->getDeclContext()),
          var->getBeginLoc(), var->getLocation(), var->getIdentifier(),
          var->getType().getUnqualifiedType(), var->getTypeSourceInfo(),
          clang::SC_None);
      definition->setPreviousDecl(const_cast<clang::VarDecl *>(var));
      // A static member is defined outside of its class.
      definition->setLexicalDeclContext(ctx_.getTranslationUnitDecl());
      ScopedValue push(is_undefined_, true);
      ConvertGlobalVarDecl(definition);
    } else {
      continue;
    }
    undefined.code = std::move(buf).str();
    if (undefined.code.empty()) {
      continue;
    }
    undefined_.try_emplace(std::move(key), std::move(undefined));
  }
  references_.clear();
}

std::string Converter::ConvertUndefinedFunction(clang::FunctionDecl *function,
                                                std::string &name) {
  ScopedValue push_fn(curr_function_, function);
  auto *method = clang::dyn_cast<clang::CXXMethodDecl>(function);
  auto *ctor = clang::dyn_cast<clang::CXXConstructorDecl>(function);
  std::string record;
  if (method) {
    record = GetRecordName(method->getParent());
    StrCat(keyword::kImpl, record, token::kOpenCurlyBracket);
  }
  name = ctor     ? GetCtorName(ctor)
         : method ? GetMethodName(method)
                  : GetNamedDeclAsString(function);
  StrCat(keyword::kPub, keyword_unsafe_, keyword::kFn, name);
  {
    PushParen paren(*this);
    if (ctor) {
      StrCat(GetConstructorSelf(), token::kComma);
    } else if (method && method->isImplicitObjectMemberFunction()) {
      StrCat(GetSelfMaybeWithMut(method), token::kComma);
    }
    ConvertFunctionParameters(function);
  }
  if (!ctor) {
    ConvertFunctionReturnType(function);
  }
  StrCat(std::format("{{ unreachable!(\"{} is never defined\") }}",
                     function->getQualifiedNameAsString()));
  if (method) {
    StrCat(token::kCloseCurlyBracket);
  }
  return method ? std::format("{}::{}", record, name) : name;
}

void Converter::EmitUndefined(std::string &out) {
  std::erase_if(undefined_, [](const auto &entry) {
    return defined_names_.contains(entry.first);
  });
  if (undefined_.empty()) {
    return;
  }
  // A rule may have replaced the references.
  std::unordered_set<std::string_view> words;
  std::string_view code = out;
  auto is_word = [](char c) { return llvm::isAlnum(c) || c == '_'; };
  for (size_t i = 0; i < code.size();) {
    size_t end = i;
    while (end < code.size() && is_word(code[end])) {
      ++end;
    }
    if (end != i) {
      words.insert(code.substr(i, end - i));
    }
    i = end + 1;
  }
  std::string definitions;
  for (const auto &[key, undefined] : undefined_) {
    if (words.contains(undefined.name)) {
      if (!undefined.is_library_constant) {
        llvm::errs() << "WARNING: no file of the program defines " << key
                     << '\n';
      }
      definitions += undefined.code + '\n';
    }
  }
  out += definitions;
}
} // namespace cpp2rust
