// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "cpp2rust_lib.h"

#include <clang/Tooling/ArgumentsAdjusters.h>
#include <clang/Tooling/CompilationDatabase.h>
#include <clang/Tooling/Tooling.h>

#include <filesystem>
#include <utility>

#include "compat/platform_flags.h"
#include "converter/converter.h"
#include "converter/models/converter_refcount.h"
#include "converter/parens.h"
#include "converter/stream_library.h"
#include "converter/unused.h"
#include "frontend_action.h"
#include "old_standard.h"

namespace cpp2rust {
namespace {
// The headers of the streams are found before all others.
constexpr const char *kStreamsFlag = "-I" STREAMS_INCLUDE_DIR;

// The library throws exceptions and uses the types at run time, also if the
// program is compiled without these, which it sees from the macros.
std::vector<std::string>
GetLanguageFlags(const std::vector<std::string> &args) {
  bool exceptions = true;
  bool rtti = true;
  for (const auto &arg : args) {
    if (arg == "-fexceptions" || arg == "-fno-exceptions") {
      exceptions = arg == "-fexceptions";
    } else if (arg == "-frtti" || arg == "-fno-rtti") {
      rtti = arg == "-frtti";
    }
  }
  // libstdc++ uses the deduced type of forward_like, which the builtin doesn't
  // have. Ranges that are piped to ranges::to need it.
  std::vector<std::string> flags{"-fno-builtin-std-forward_like"};
  if (!exceptions || !rtti) {
    flags.push_back("-Wno-builtin-macro-redefined");
  }
  if (!exceptions) {
    flags.insert(flags.end(),
                 {"-fexceptions", "-U__cpp_exceptions", "-U__EXCEPTIONS"});
  }
  if (!rtti) {
    flags.insert(flags.end(), {"-frtti", "-U__cpp_rtti", "-U__GXX_RTTI"});
  }
  if (ReplacesOldStandard() && IsOldStandard(args)) {
    auto standard_flags = GetNewStandardFlags(args);
    flags.insert(flags.end(), standard_flags.begin(), standard_flags.end());
  }
  return flags;
}

class FindLibraryHeadersFactory : public clang::tooling::FrontendActionFactory {
public:
  explicit FindLibraryHeadersFactory(bool &found) : found_(found) {}

  std::unique_ptr<clang::FrontendAction> create() override {
    return std::make_unique<FindLibraryHeaders>(found_);
  }

private:
  bool &found_;
};

// Adds what depends on all files.
std::string FinishProgram(Model model, std::string rs_code, bool omit_unused) {
  Converter::EmitUndefined(rs_code);
  Converter::EmitOpaqueRecords(model, rs_code);
  Converter::EmitUndefinedRecordTraits(model, rs_code);
  Converter::EmitDeferredImpls(rs_code);
  Converter::EmitGlobalInits(model, rs_code);
  Converter::EmitRecursionLimit(rs_code);
  rs_code = RemoveRedundantParens(std::move(rs_code));
  return omit_unused ? RemoveUnused(std::move(rs_code)) : rs_code;
}
} // namespace

std::string TranspileSrc(std::string_view cc_code, Model model,
                         const std::vector<std::string_view> &cxx_flags,
                         const std::string &rules_dir,
                         std::string_view filename, bool omit_unused) {
  auto tool_args = getPlatformClangBeginFlags();
  tool_args.push_back("-fparse-all-comments");
  tool_args.insert(tool_args.end(), cxx_flags.begin(), cxx_flags.end());
  auto end_flags = getPlatformClangEndFlags();
  tool_args.insert(tool_args.end(), end_flags.begin(), end_flags.end());

  auto run_action = [&](std::unique_ptr<clang::FrontendAction> action) {
    clang::tooling::runToolOnCodeWithArgs(
        std::move(action), cc_code, tool_args,
        std::filesystem::path(filename).filename().string(),
        filename.ends_with(".c") ? CLANG_C_COMPILER : CLANG_CXX_COMPILER);
  };
  if (IsOldStandard(tool_args)) {
    bool includes_library = false;
    run_action(std::make_unique<FindLibraryHeaders>(includes_library));
    if (includes_library) {
      SelectNewStandard();
    }
  }
  auto language_flags = GetLanguageFlags(tool_args);
  tool_args.insert(tool_args.end(), language_flags.begin(),
                   language_flags.end());

  std::string rs_code;
  if (UsesStreamLibrary()) {
    tool_args.insert(tool_args.begin(), kStreamsFlag);
  }
  auto run = [&] {
    run_action(std::make_unique<FrontendAction>(rs_code, model, /*first=*/true,
                                                rules_dir));
  };
  run();
  if (NeedsStreamLibrary()) {
    SelectStreamLibrary();
    tool_args.insert(tool_args.begin(), kStreamsFlag);
    run();
  }
  return FinishProgram(model, std::move(rs_code), omit_unused);
}

std::string TranspileDir(std::string_view build_dir, Model model,
                         const std::string &rules_dir, bool omit_unused) {
  std::string error_message;
  auto compile_dbase = clang::tooling::CompilationDatabase::loadFromDirectory(
      build_dir, error_message);
  if (!compile_dbase) {
    return {};
  }

  std::vector<std::string> files;
  std::vector<std::string> old_files;
  for (const auto &compile_command : compile_dbase->getAllCompileCommands()) {
    files.emplace_back(compile_command.Filename);
    if (IsOldStandard(compile_command.CommandLine)) {
      old_files.emplace_back(compile_command.Filename);
    }
  }
  if (!old_files.empty()) {
    bool includes_library = false;
    clang::tooling::ClangTool tool(*compile_dbase, old_files);
    tool.appendArgumentsAdjuster(clang::tooling::getInsertArgumentAdjuster(
        getPlatformClangBeginFlags(),
        clang::tooling::ArgumentInsertPosition::BEGIN));
    FindLibraryHeadersFactory factory(includes_library);
    tool.run(&factory);
    if (includes_library) {
      SelectNewStandard();
    }
  }

  clang::tooling::ClangTool Tool(*compile_dbase, files);
  Tool.appendArgumentsAdjuster(clang::tooling::getInsertArgumentAdjuster(
      getPlatformClangBeginFlags(),
      clang::tooling::ArgumentInsertPosition::BEGIN));
  Tool.appendArgumentsAdjuster(clang::tooling::getInsertArgumentAdjuster(
      getPlatformClangEndFlags(), clang::tooling::ArgumentInsertPosition::END));
  // Redefine __FILE__ to use just the basename, so the generated code
  // doesn't contain system-specific absolute paths.
  Tool.appendArgumentsAdjuster(
      [](const clang::tooling::CommandLineArguments &args,
         llvm::StringRef filename) {
        auto result = args;
        auto language_flags = GetLanguageFlags(args);
        result.insert(result.end(), language_flags.begin(),
                      language_flags.end());
        auto basename =
            std::filesystem::path(filename.str()).filename().string();
        result.push_back("-Wno-builtin-macro-redefined");
        result.push_back("-D__FILE__=\"" + basename + '"');
        return result;
      });

  auto use_stream_library = [&] {
    SelectStreamLibrary();
    Tool.appendArgumentsAdjuster(clang::tooling::getInsertArgumentAdjuster(
        kStreamsFlag, clang::tooling::ArgumentInsertPosition::BEGIN));
  };
  if (UsesStreamLibrary()) {
    use_stream_library();
  }

  if (files.size() > 1) {
    // The second run reports the errors.
    clang::IgnoringDiagConsumer ignore_diagnostics;
    Tool.setDiagnosticConsumer(&ignore_diagnostics);
    Tool.run(clang::tooling::newFrontendActionFactory<HierarchyAction>().get());
    Tool.setDiagnosticConsumer(nullptr);
    if (NeedsStreamLibrary()) {
      use_stream_library();
    }
  }

  std::string rs_code;
  FrontendActionFactory factory(rs_code, model, rules_dir);
  Tool.run(&factory);
  if (NeedsStreamLibrary() && rs_code.empty()) {
    use_stream_library();
    FrontendActionFactory factory(rs_code, model, rules_dir);
    Tool.run(&factory);
  }
  return FinishProgram(model, std::move(rs_code), omit_unused);
}
} // namespace cpp2rust
