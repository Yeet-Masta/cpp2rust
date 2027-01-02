// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/exceptions.h"

#include <clang/AST/ExprCXX.h>
#include <clang/AST/Mangle.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/AST/StmtCXX.h>
#include <clang/Basic/SourceManager.h>

#include "converter/converter_lib.h"
#include "converter/exception_specifications.h"
#include "converter/library_uses.h"
#include "converter/program_visitor.h"

namespace cpp2rust {
namespace {
// The types of pointers that the handlers of the translation unit catch.
std::vector<clang::QualType> caught_pointers;

class ExceptionVisitor : public ProgramVisitor<ExceptionVisitor> {
public:
  explicit ExceptionVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitImplicitCode() const { return true; }

  bool TraverseDecl(clang::Decl *decl) {
    if (!ForEachHiddenSpecialization(
            decl, [&](clang::Decl *spec) { return TraverseDecl(spec); })) {
      return false;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitCXXThrowExpr(clang::CXXThrowExpr *expr) {
    auto *object = expr->getSubExpr();
    if (!object || object->isTypeDependent() ||
        clang::isa<clang::CXXNewExpr>(IgnoreCleanups(object))) {
      return true;
    }
    auto *allocation = Allocate(IgnoreCleanups(object));
    if (auto *cleanups = clang::dyn_cast<clang::ExprWithCleanups>(object)) {
      cleanups->setSubExpr(allocation);
    } else {
      *expr->child_begin() = allocation;
    }
    return true;
  }

  bool VisitCXXCatchStmt(clang::CXXCatchStmt *stmt) {
    auto *var = stmt->getExceptionDecl();
    if (!var || var->getType()->isDependentType() ||
        !seen_.insert(var).second) {
      return true;
    }
    auto type = var->getType();
    auto object = type.getNonReferenceType().getUnqualifiedType();
    if (object->isPointerType() || object->isMemberPointerType()) {
      auto pointer = object.getCanonicalType();
      if (!llvm::is_contained(caught_pointers, pointer)) {
        caught_pointers.push_back(pointer);
      }
    }
    auto *thrown = clang::VarDecl::Create(
        ctx_, var->getDeclContext(), var->getLocation(), var->getLocation(),
        &ctx_.Idents.get(kThrownObject), ctx_.getLValueReferenceType(object),
        /*TInfo=*/nullptr, clang::SC_None);
    thrown->setReferenced();
    thrown->setIsUsed();
    clang::Expr *ref = clang::DeclRefExpr::Create(
        ctx_, {}, {}, thrown, /*RefersToEnclosingVariableOrCapture=*/false,
        var->getLocation(), object, clang::VK_LValue);
    auto cast = [&](clang::QualType to, clang::CastKind kind,
                    clang::ExprValueKind value) {
      return clang::ImplicitCastExpr::Create(ctx_, to, kind, ref, nullptr,
                                             value, clang::FPOptionsOverride());
    };
    if (type->isReferenceType()) {
      auto referred = type.getNonReferenceType();
      var->setInit(referred == object
                       ? ref
                       : cast(referred, clang::CK_NoOp, clang::VK_LValue));
    } else if (var->getInit()) {
      ReplaceOpaqueValue(var->getInit(), ref);
    } else if (auto *record = object->getAsCXXRecordDecl()) {
      // A trivial copy has no initializer.
      for (auto *ctor : record->ctors()) {
        if (ctor->isCopyConstructor()) {
          var->setInit(MakeConstructExpr(
              ctx_, object, ctor,
              {cast(object.withConst(), clang::CK_NoOp, clang::VK_LValue)}));
          break;
        }
      }
    } else {
      var->setInit(cast(object, clang::CK_LValueToRValue, clang::VK_PRValue));
    }
    return true;
  }

private:
  static clang::Expr *IgnoreCleanups(clang::Expr *expr) {
    auto *cleanups = clang::dyn_cast<clang::ExprWithCleanups>(expr);
    return cleanups ? cleanups->getSubExpr() : expr;
  }

  clang::Expr *Allocate(clang::Expr *object) {
    auto type = object->getType().getUnqualifiedType();
    if (auto *bind = clang::dyn_cast<clang::CXXBindTemporaryExpr>(object)) {
      object = bind->getSubExpr();
    }
    return MakeNew(ctx_, type, object);
  }

  // The copy of the object of an exception is of an opaque value.
  void ReplaceOpaqueValue(clang::Stmt *stmt, clang::Expr *ref) {
    if (!stmt) {
      return;
    }
    for (auto &child : stmt->children()) {
      if (clang::isa_and_nonnull<clang::OpaqueValueExpr>(child)) {
        child = ref;
      } else {
        ReplaceOpaqueValue(child, ref);
      }
    }
  }

  clang::ASTContext &ctx_;
  llvm::DenseSet<const clang::VarDecl *> seen_;
};

class CatchVisitor : public clang::RecursiveASTVisitor<CatchVisitor> {
public:
  bool TraverseDecl(clang::Decl *decl) {
    return (decl &&
            !clang::isa<clang::TranslationUnitDecl, clang::LinkageSpecDecl>(
                decl) &&
            (decl->getASTContext().getSourceManager().isInSystemHeader(
                 decl->getLocation()) ||
             IsInLibraryHeader(decl))) ||
           RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitCXXTryStmt(clang::CXXTryStmt *) {
    found_ = true;
    return false;
  }

  bool VisitFunctionDecl(clang::FunctionDecl *function) {
    found_ |= function->doesThisDeclarationHaveABody() &&
              HasCheckedSpecification(function);
    return !found_;
  }

  // Its exceptions are caught for the promise.
  bool VisitCoroutineBodyStmt(clang::CoroutineBodyStmt *) {
    found_ = true;
    return false;
  }

  bool Found() const { return found_; }

private:
  bool found_ = false;
};

class UnexpectedVisitor : public ProgramVisitor<UnexpectedVisitor> {
public:
  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    auto *function = clang::dyn_cast<clang::FunctionDecl>(expr->getDecl());
    found_ = function && function->isInStdNamespace() &&
             function->getIdentifier() &&
             function->getName() == "set_unexpected";
    return !found_;
  }

  bool Found() const { return found_; }

private:
  bool found_ = false;
};

bool catches_exceptions = false;
bool replaces_unexpected = false;
} // namespace

void PrepareExceptions(clang::ASTContext &ctx) {
  caught_pointers.clear();
  if (ctx.getLangOpts().CPlusPlus) {
    ExceptionVisitor(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
  }
}

llvm::ArrayRef<clang::QualType> GetCaughtPointers() { return caught_pointers; }

void CollectCatches(clang::ASTContext &ctx) {
  UnexpectedVisitor unexpected;
  unexpected.TraverseDecl(ctx.getTranslationUnitDecl());
  replaces_unexpected |= unexpected.Found();
  CatchVisitor visitor;
  visitor.TraverseDecl(ctx.getTranslationUnitDecl());
  catches_exceptions |= visitor.Found();
}

bool CatchesExceptions() { return catches_exceptions; }

bool ReplacesUnexpected() { return replaces_unexpected; }

std::string GetExceptionTypeName(clang::ASTContext &ctx, clang::QualType type) {
  std::unique_ptr<clang::MangleContext> mangle(ctx.createMangleContext());
  std::string name;
  llvm::raw_string_ostream os(name);
  mangle->mangleCXXRTTIName(type.getCanonicalType().getUnqualifiedType(), os);
  return name.substr(std::string_view("_ZTS").size());
}
} // namespace cpp2rust
