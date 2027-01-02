// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "ast_consumer.h"

#include <llvm/Support/ErrorHandling.h>
#include <llvm/Support/PrettyStackTrace.h>
#include <llvm/Support/raw_ostream.h>

#include "converter/allocation.h"
#include "converter/array_lengths.h"
#include "converter/complex_numbers.h"
#include "converter/compound_literals.h"
#include "converter/computed_gotos.h"
#include "converter/constant_objects.h"
#include "converter/converter.h"
#include "converter/converter_lib.h"
#include "converter/coroutines.h"
#include "converter/destructors.h"
#include "converter/embeds.h"
#include "converter/evaluated_operands.h"
#include "converter/exception_specifications.h"
#include "converter/exceptions.h"
#include "converter/expansion_statements.h"
#include "converter/foreign_records.h"
#include "converter/jumps.h"
#include "converter/member_calls.h"
#include "converter/returned_variables.h"
#include "converter/rules/registry.h"
#include "converter/stream_library.h"
#include "converter/symbols.h"
#include "converter/template_objects.h"
#include "converter/threads.h"
#include "converter/unprototyped_calls.h"
#include "converter/variable_arrays.h"
#include "old_standard.h"

namespace cpp2rust {
namespace {
// Tells which source code was being converted in case of a crash.
class CrashContext : public llvm::PrettyStackTraceEntry {
public:
  explicit CrashContext(const Converter &converter) : converter_(converter) {}

  void print(llvm::raw_ostream &os) const override {
    os << "while translating the code at ";
    converter_.PrintLocation(os);
    os << '\n';
  }

private:
  const Converter &converter_;
};
} // namespace

void ASTConsumer::HandleTranslationUnit(clang::ASTContext &ctx) {
  // It is parsed again.
  if (NeedsStreamLibrary()) {
    return;
  }
  if (CI_.getDiagnostics().hasErrorOccurred()) {
    llvm::report_fatal_error(
        "the translation unit and its loaded rules do not compile");
  }
  ExpandEmbeds(ctx);
  UnrollExpansionStatements(ctx);
  NameTemplateObjects(ctx);
  EvaluateConstantObjects(ctx);
  RewriteMemberPointerCalls(ctx);
  ConvertUnprototypedArguments(ctx);
  NameCompoundLiterals(ctx);
  if (ReplacesOldStandard()) {
    AllowThrowingDestructors(CI_.getSema());
  }
  CheckExceptionSpecifications(CI_.getSema());
  PrepareExceptions(ctx);
  PrepareCoroutines(ctx);
  NameComplexParts(ctx);
  SeparateUnusedOperands(ctx);
  FlattenVariableArrays(CI_.getSema());
  ReplaceComputedGotos(ctx);
  CollectJumps(ctx);
  BindReturnedVariables(ctx);
  CollectThreads(ctx);
  ResetBaseFields();
  CollectAllocationFunctions(ctx);
  CheckArrayLengths(CI_.getSema());
  CollectHierarchies(ctx);
  WriteDestructorsOfBases(CI_.getSema());
  RuleRegistry::Load(CI_.getSema(), model_);
  CollectForeignRecords(ctx, model_);
  ResolveSymbols(CI_.getSema());
  auto converter = CreateConverter(rs_code_, ctx, model_, rules_dir_);
  converter->SetSema(CI_.getSema());
  converter->SetRequirements(requirements_);
  if (first_) {
    converter->EmitFilePreamble();
  }
  CrashContext context(*converter);
  converter->TraverseDecl(ctx.getTranslationUnitDecl());
  converter->DeclareUndefined();
}

void HierarchyConsumer::HandleTranslationUnit(clang::ASTContext &ctx) {
  ExpandEmbeds(ctx);
  UnrollExpansionStatements(ctx);
  CollectAllocationFunctions(ctx);
  CollectHierarchies(ctx);
  CollectCatches(ctx);
  CollectThreads(ctx);
  CollectStreamUses(ctx);
  CollectSymbols(ctx);
}
} // namespace cpp2rust
