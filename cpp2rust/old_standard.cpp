// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "old_standard.h"

#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/Lex/PPCallbacks.h>
#include <clang/Lex/Preprocessor.h>
#include <clang/Sema/Sema.h>

#include <memory>

namespace cpp2rust {
namespace {
bool replaces_old_standard = false;

// The value of the last -std flag.
llvm::StringRef GetStandard(const std::vector<std::string> &args) {
  llvm::StringRef standard;
  for (llvm::StringRef arg : args) {
    if (arg.consume_front("-std=") || arg.consume_front("--std=")) {
      standard = arg;
    }
  }
  return standard;
}

class LibraryHeaderCallbacks : public clang::PPCallbacks {
public:
  explicit LibraryHeaderCallbacks(bool &found) : found_(found) {}

  void InclusionDirective(clang::SourceLocation, const clang::Token &,
                          llvm::StringRef file_name, bool is_angled,
                          clang::CharSourceRange, clang::OptionalFileEntryRef,
                          llvm::StringRef, llvm::StringRef,
                          const clang::Module *, bool,
                          clang::SrcMgr::CharacteristicKind) override {
    found_ |= is_angled && !file_name.contains('.');
  }

private:
  bool &found_;
};

class DestructorVisitor : public clang::RecursiveASTVisitor<DestructorVisitor> {
public:
  explicit DestructorVisitor(clang::Sema &sema) : sema_(sema) {}

  bool shouldVisitTemplateInstantiations() const { return true; }

  // The bases and the types of the fields come before a class.
  bool VisitCXXRecordDecl(clang::CXXRecordDecl *record) {
    if (!record->isThisDeclarationADefinition() || record->isDependentType() ||
        record->isInStdNamespace()) {
      return true;
    }
    auto *destructor = record->getDestructor();
    if (destructor && CanThrow(record, destructor)) {
      throwing_.insert(record);
      sema_.Context.adjustExceptionSpec(destructor, {clang::EST_None});
    }
    return true;
  }

private:
  bool CanThrow(clang::CXXRecordDecl *record,
                clang::CXXDestructorDecl *destructor) {
    if (destructor->isUserProvided()) {
      auto *info = destructor->getTypeSourceInfo();
      auto *proto =
          info ? info->getType()->getAs<clang::FunctionProtoType>() : nullptr;
      if (!proto || proto->getExceptionSpecType() == clang::EST_DynamicNone ||
          proto->getExceptionSpecType() == clang::EST_Dynamic) {
        return false;
      }
      const clang::FunctionDecl *definition = nullptr;
      if (!destructor->isDefined(definition) ||
          (definition->getBody() &&
           sema_.canThrow(definition->getBody()) != clang::CT_Cannot)) {
        return true;
      }
    }
    for (const auto &base : record->bases()) {
      if (Throws(base.getType())) {
        return true;
      }
    }
    for (auto *field : record->fields()) {
      if (Throws(sema_.Context.getBaseElementType(field->getType()))) {
        return true;
      }
    }
    return false;
  }

  bool Throws(clang::QualType type) const {
    auto *record = type->getAsCXXRecordDecl();
    return record && record->hasDefinition() &&
           throwing_.contains(record->getDefinition());
  }

  clang::Sema &sema_;
  llvm::DenseSet<const clang::CXXRecordDecl *> throwing_;
};
} // namespace

bool IsOldStandard(const std::vector<std::string> &args) {
  auto standard = GetStandard(args);
  return standard == "c++98" || standard == "c++03" || standard == "gnu++98" ||
         standard == "gnu++03";
}

std::vector<std::string>
GetNewStandardFlags(const std::vector<std::string> &args) {
  return {GetStandard(args).starts_with("gnu") ? "-std=gnu++11" : "-std=c++11",
          "-Wno-c++11-narrowing", "-Wno-reserved-user-defined-literal",
          "-Wno-writable-strings"};
}

bool ReplacesOldStandard() { return replaces_old_standard; }

void SelectNewStandard() { replaces_old_standard = true; }

bool FindLibraryHeaders::BeginSourceFileAction(clang::CompilerInstance &CI) {
  // What is wrong is reported by the next run.
  CI.getDiagnostics().setSuppressAllDiagnostics(true);
  CI.getPreprocessor().addPPCallbacks(
      std::make_unique<LibraryHeaderCallbacks>(found_));
  return true;
}

void AllowThrowingDestructors(clang::Sema &sema) {
  DestructorVisitor(sema).TraverseDecl(sema.Context.getTranslationUnitDecl());
}
} // namespace cpp2rust
