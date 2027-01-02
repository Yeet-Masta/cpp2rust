#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTConsumer.h>
#include <clang/Frontend/CompilerInstance.h>
#include <clang/Frontend/FrontendAction.h>
#include <clang/Lex/Preprocessor.h>
#include <clang/Lex/PreprocessorOptions.h>
#include <clang/Tooling/Tooling.h>
#include <llvm/Support/MemoryBuffer.h>

#include <memory>
#include <string>
#include <vector>

#include "ast_consumer.h"
#include "converter/converter_lib.h"
#include "converter/factory.h"
#include "converter/foreign_records.h"
#include "converter/rules/rules_loader.h"
#include "converter/storage_layout.h"
#include "library_keywords.h"
#include "translated_headers.h"

namespace cpp2rust {
class FrontendAction : public clang::ASTFrontendAction {
public:
  explicit FrontendAction(std::string &rs_code, Model model, bool first,
                          const std::string &rules_dir)
      : rs_code_(rs_code), model_(model), first_(first), rules_dir_(rules_dir) {
  }

  std::unique_ptr<clang::ASTConsumer>
  CreateASTConsumer(clang::CompilerInstance &CI,
                    llvm::StringRef InFile) override {
    return std::make_unique<ASTConsumer>(rs_code_, model_, first_, CI,
                                         rules_dir_, requirements_);
  }

  bool BeginInvocation(clang::CompilerInstance &CI) override {
    for (const auto &input : CI.getFrontendOpts().Inputs) {
      auto path = input.getFile();
      auto buffer = CI.getFileManager().getBufferForFile(path);
      if (!buffer) {
        continue;
      }
      auto code = (*buffer)->getBuffer().str() + "\n;\n#pragma " +
                  RulesLoader::kPragmaName + '\n';
      CI.getPreprocessorOpts().addRemappedFile(
          path, llvm::MemoryBuffer::getMemBufferCopy(code, path).release());
    }
    return true;
  }

  bool BeginSourceFileAction(clang::CompilerInstance &CI) override {
    ForgetDeclarations();
    ForgetForeignRecords();
    AddLibraryKeywords(CI);
    CI.getPreprocessor().addPPCallbacks(
        std::make_unique<TranslatedHeaders>(CI.getSourceManager()));
    CI.getPreprocessor().AddPragmaHandler(
        new RulesLoader::PragmaHandler(CI, model_, requirements_));
    return true;
  }

  // Clang doesn't declare the builtins if the source is set earlier.
  void ExecuteAction() override {
    SetStorageLayout(getCompilerInstance().getASTContext());
    clang::ASTFrontendAction::ExecuteAction();
  }

private:
  std::string &rs_code_;
  Model model_;
  bool first_;
  const std::string &rules_dir_;
  std::vector<RuleRegistry::RequirementImpl> requirements_;
};

// Collects the classes with virtual methods of a translation unit. The
// translation of a class depends on the classes derived from it, which may be
// in other translation units.
class HierarchyAction : public clang::ASTFrontendAction {
public:
  std::unique_ptr<clang::ASTConsumer>
  CreateASTConsumer(clang::CompilerInstance &, llvm::StringRef) override {
    return std::make_unique<HierarchyConsumer>();
  }

  bool BeginSourceFileAction(clang::CompilerInstance &CI) override {
    ForgetDeclarations();
    ForgetForeignRecords();
    AddLibraryKeywords(CI);
    CI.getPreprocessor().addPPCallbacks(
        std::make_unique<TranslatedHeaders>(CI.getSourceManager()));
    return true;
  }

  void ExecuteAction() override {
    SetStorageLayout(getCompilerInstance().getASTContext());
    clang::ASTFrontendAction::ExecuteAction();
  }
};

class FrontendActionFactory : public clang::tooling::FrontendActionFactory {
public:
  explicit FrontendActionFactory(std::string &rs_code, Model model,
                                 const std::string &rules_dir)
      : rs_code_(rs_code), model_(model), rules_dir_(rules_dir) {}

  std::unique_ptr<clang::FrontendAction> create() override {
    bool f = first_;
    first_ = false;
    return std::make_unique<FrontendAction>(rs_code_, model_, f, rules_dir_);
  }

private:
  std::string &rs_code_;
  Model model_;
  bool first_ = true;
  const std::string &rules_dir_;
};
} // namespace cpp2rust
