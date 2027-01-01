// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/destructors.h"

#include <vector>

#include "converter/converter_lib.h"
#include "converter/program_visitor.h"

namespace cpp2rust {
namespace {
class BaseVisitor : public ProgramVisitor<BaseVisitor> {
public:
  bool VisitCXXRecordDecl(clang::CXXRecordDecl *decl) {
    if (decl->isThisDeclarationADefinition() && !decl->isInvalidDecl() &&
        !decl->isDependentContext() && IsUserDefinedDecl(decl) &&
        UsesVTable(decl) && IsPolymorphicBase(decl) &&
        llvm::any_of(decl->fields(), [](const clang::FieldDecl *field) {
          return TypeNeedsDestruction(field->getType());
        })) {
      bases.push_back(decl);
    }
    return true;
  }

  std::vector<clang::CXXRecordDecl *> bases;
};
} // namespace

void WriteDestructorsOfBases(clang::Sema &sema) {
  auto &ctx = sema.getASTContext();
  BaseVisitor visitor;
  visitor.TraverseDecl(ctx.getTranslationUnitDecl());
  for (auto *decl : visitor.bases) {
    auto *dtor = sema.LookupDestructor(decl);
    if (!dtor || dtor->isUserProvided() || dtor->isDeleted()) {
      continue;
    }
    if (!dtor->hasBody()) {
      sema.DefineImplicitDestructor(decl->getLocation(), dtor);
    }
    dtor->setBody(
        clang::CompoundStmt::Create(ctx, {}, clang::FPOptionsOverride(),
                                    decl->getLocation(), decl->getLocation()));
    dtor->setImplicit(false);
    dtor->setDefaulted(false);
    dtor->setExplicitlyDefaulted(false);
  }
}
} // namespace cpp2rust
