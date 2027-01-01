// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/exception_specifications.h"

#include <clang/Basic/Builtins.h>
#include <clang/Basic/SourceManager.h>
#include <clang/Sema/Lookup.h>

#include <vector>

#include "converter/exceptions.h"
#include "converter/program_visitor.h"

namespace cpp2rust {
namespace {
class SpecificationVisitor : public ProgramVisitor<SpecificationVisitor> {
public:
  explicit SpecificationVisitor(clang::Sema &sema)
      : sema_(sema), ctx_(sema.Context) {}

  bool VisitFunctionDecl(clang::FunctionDecl *function) {
    if (function->doesThisDeclarationHaveABody() &&
        HasCheckedSpecification(function)) {
      functions_.push_back(function);
    }
    return true;
  }

  void AddHandlers() {
    for (auto *function : functions_) {
      AddHandlers(function);
    }
  }

private:
  void AddHandlers(clang::FunctionDecl *function) {
    auto *body = function->getBody();
    function_ = function;
    loc_ = body->getBeginLoc();
    allowed_ =
        function->getType()->castAs<clang::FunctionProtoType>()->exceptions();
    // The exception of the handler is allowed, or replaced.
    std::vector<clang::Stmt *> replace;
    for (auto type : allowed_) {
      auto *record = type->getAsCXXRecordDecl();
      if (record && record->isInStdNamespace() &&
          record->getName() == "bad_exception") {
        auto object = sema_.BuildCXXTypeConstructExpr(
            ctx_.getTrivialTypeSourceInfo(type, loc_), loc_, {}, loc_,
            /*ListInitialization=*/false);
        replace.push_back(sema_.BuildCXXThrow(loc_, object.get(), false).get());
      }
    }
    replace.push_back(Call("terminate"));
    auto *unexpected = MakeTry(MakeBlock({Call("unexpected")}), replace);
    std::vector<clang::Stmt *> statements{unexpected};
    auto *compound = clang::dyn_cast<clang::CompoundStmt>(body);
    auto *checked =
        MakeTry(compound ? compound : MakeBlock({body}), statements);
    if (clang::isa<clang::CXXConstructorDecl>(function) && compound) {
      // The initializers of the members are checked too.
      function->setBody(checked);
    } else {
      function->setBody(MakeBlock({checked}));
    }
  }

  clang::CompoundStmt *MakeBlock(llvm::ArrayRef<clang::Stmt *> statements) {
    return clang::CompoundStmt::Create(ctx_, statements,
                                       clang::FPOptionsOverride(), loc_, loc_);
  }

  // Throws the exceptions of the specification again, and handles the others.
  clang::Stmt *MakeTry(clang::CompoundStmt *body,
                       llvm::ArrayRef<clang::Stmt *> others) {
    std::vector<clang::Stmt *> handlers;
    for (auto type : allowed_) {
      type = ctx_.getLValueReferenceType(type.getNonReferenceType());
      auto *var = clang::VarDecl::Create(
          ctx_, function_, loc_, loc_, /*Id=*/nullptr, type,
          ctx_.getTrivialTypeSourceInfo(type, loc_), clang::SC_None);
      var->setExceptionVariable(true);
      auto *rethrow = new (ctx_) clang::CXXThrowExpr(
          nullptr, ctx_.VoidTy, loc_, /*IsThrownVariableInScope=*/false);
      handlers.push_back(
          new (ctx_) clang::CXXCatchStmt(loc_, var, MakeBlock({rethrow})));
    }
    handlers.push_back(
        new (ctx_) clang::CXXCatchStmt(loc_, nullptr, MakeBlock(others)));
    return clang::CXXTryStmt::Create(ctx_, loc_, body, handlers);
  }

  // Calls a function of <exception>, without which the program can't replace
  // what it does.
  clang::Stmt *Call(llvm::StringRef name) {
    if (auto *std = sema_.getStdNamespace()) {
      clang::LookupResult result(sema_, &ctx_.Idents.get(name), loc_,
                                 clang::Sema::LookupOrdinaryName);
      result.suppressDiagnostics();
      sema_.LookupQualifiedName(result, std);
      if (auto *function = result.getAsSingle<clang::FunctionDecl>()) {
        auto *callee = sema_.BuildDeclRefExpr(function, function->getType(),
                                              clang::VK_LValue, loc_);
        return sema_.BuildCallExpr(nullptr, callee, loc_, {}, loc_).get();
      }
    }
    return sema_.BuildBuiltinCallExpr(loc_, clang::Builtin::BI__builtin_abort,
                                      {});
  }

  clang::Sema &sema_;
  clang::ASTContext &ctx_;
  std::vector<clang::FunctionDecl *> functions_;

  // Those of the function whose handlers are added.
  clang::FunctionDecl *function_ = nullptr;
  clang::SourceLocation loc_;
  llvm::ArrayRef<clang::QualType> allowed_;
};
} // namespace

bool HasCheckedSpecification(const clang::FunctionDecl *function) {
  auto *proto = function->getType()->getAs<clang::FunctionProtoType>();
  if (!proto || function->isDependentContext() || function->isImplicit() ||
      function->getASTContext().getSourceManager().isInSystemHeader(
          function->getLocation())) {
    return false;
  }
  auto kind = proto->getExceptionSpecType();
  // An empty one is the same as noexcept unless std::unexpected is replaced.
  return kind == clang::EST_Dynamic ||
         (kind == clang::EST_DynamicNone && ReplacesUnexpected() &&
          !function->getASTContext().getLangOpts().CPlusPlus17);
}

void CheckExceptionSpecifications(clang::Sema &sema) {
  SpecificationVisitor visitor(sema);
  visitor.TraverseDecl(sema.Context.getTranslationUnitDecl());
  visitor.AddHandlers();
}
} // namespace cpp2rust
