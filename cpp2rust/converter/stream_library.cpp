// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "stream_library.h"

#include <clang/AST/DeclTemplate.h>
#include <clang/Basic/SourceManager.h>
#include <llvm/ADT/StringSet.h>

#include "converter/program_visitor.h"
#include "library_uses.h"

namespace cpp2rust {
namespace {
bool uses_library = false;
bool needs_library = false;

const llvm::StringSet<> kStreams = {
    "ios_base",           "basic_ios",           "basic_streambuf",
    "basic_istream",      "basic_ostream",       "basic_iostream",
    "basic_stringbuf",    "basic_istringstream", "basic_ostringstream",
    "basic_stringstream", "basic_filebuf",       "basic_ifstream",
    "basic_ofstream",     "basic_fstream",
};

// The classes that only the headers define.
const llvm::StringSet<> kLibraryOnly = {
    "locale",
    "ctype_base",
    "ctype",
    "ctype_byname",
    "codecvt_base",
    "codecvt",
    "codecvt_byname",
    "codecvt_utf8",
    "codecvt_utf16",
    "codecvt_utf8_utf16",
    "wstring_convert",
    "wbuffer_convert",
    "num_get",
    "num_put",
    "numpunct",
    "numpunct_byname",
    "collate",
    "collate_byname",
    "time_base",
    "time_get",
    "time_get_byname",
    "time_put",
    "time_put_byname",
    "money_base",
    "money_get",
    "money_put",
    "moneypunct",
    "moneypunct_byname",
    "messages_base",
    "messages",
    "messages_byname",
    "__cpp2rust_money",
    "basic_syncbuf",
    "basic_osyncstream",
    "basic_spanbuf",
    "basic_ispanstream",
    "basic_ospanstream",
    "basic_spanstream",
};

bool IsOfChar(const clang::CXXRecordDecl *record) {
  auto *spec = llvm::dyn_cast<clang::ClassTemplateSpecializationDecl>(record);
  if (!spec) {
    return true;
  }
  return llvm::all_of(spec->getTemplateArgs().asArray(), [](const auto &arg) {
    if (arg.getKind() != clang::TemplateArgument::Type) {
      return true;
    }
    auto type = arg.getAsType();
    if (type->isDependentType() || type->isCharType()) {
      return true;
    }
    auto *decl = type->getAsCXXRecordDecl();
    return decl && decl->isInStdNamespace() && decl->getIdentifier() &&
           (decl->getName() == "char_traits" ||
            decl->getName() == "allocator") &&
           IsOfChar(decl);
  });
}

class StreamUseVisitor : public ProgramVisitor<StreamUseVisitor> {
public:
  bool shouldVisitImplicitCode() const { return true; }

  bool TraverseDecl(clang::Decl *decl) {
    return (decl &&
            !clang::isa<clang::TranslationUnitDecl, clang::LinkageSpecDecl>(
                decl) &&
            (decl->getASTContext().getSourceManager().isInSystemHeader(
                 decl->getLocation()) ||
             IsInLibraryHeader(decl))) ||
           RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitExpr(clang::Expr *expr) { return CheckType(expr->getType()); }

  bool VisitCXXDynamicCastExpr(clang::CXXDynamicCastExpr *expr) {
    auto *record = expr->getSubExpr()
                       ->getType()
                       .getNonReferenceType()
                       ->getPointeeCXXRecordDecl();
    if (!record) {
      record = expr->getSubExpr()->getType()->getAsCXXRecordDecl();
    }
    return !record || !IsStreamClass(record) || Found();
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    auto *var = clang::dyn_cast<clang::VarDecl>(expr->getDecl());
    return !var || !var->isStaticDataMember() ||
           !var->getName().ends_with("noreplace") ||
           !IsStreamClass(
               clang::cast<clang::CXXRecordDecl>(var->getDeclContext())) ||
           Found();
  }

  // The translation of a std::streampos is a number without a state.
  bool VisitMemberExpr(clang::MemberExpr *expr) {
    auto *method = clang::dyn_cast<clang::CXXMethodDecl>(expr->getMemberDecl());
    return !method || !method->getIdentifier() ||
           method->getName() != "state" || !IsPosition(method->getParent()) ||
           Found();
  }

  bool VisitValueDecl(clang::ValueDecl *decl) {
    // The rules only have the buffers of the streams.
    auto *object = decl->getType()->getAsCXXRecordDecl();
    if (object && IsStreamClass(object) && object->getName().ends_with("buf")) {
      return Found();
    }
    return CheckType(decl->getType());
  }

  bool VisitTypedefNameDecl(clang::TypedefNameDecl *decl) {
    return CheckType(decl->getUnderlyingType());
  }

  bool VisitCXXRecordDecl(clang::CXXRecordDecl *decl) {
    if (!decl->isThisDeclarationADefinition()) {
      return true;
    }
    return llvm::all_of(decl->bases(),
                        [&](const auto &base) {
                          auto *record = base.getType()->getAsCXXRecordDecl();
                          return !record || (!IsStreamClass(record) &&
                                             CheckRecord(record));
                        }) ||
           Found();
  }

private:
  static bool Found() {
    RequireStreamLibrary();
    return false;
  }

  static bool CheckType(clang::QualType type) {
    while (!type.isNull()) {
      auto pointee = type->getPointeeType();
      if (pointee.isNull()) {
        break;
      }
      type = pointee;
    }
    if (type.isNull()) {
      return true;
    }
    if (auto *function = type->getAs<clang::FunctionProtoType>()) {
      return CheckType(function->getReturnType()) &&
             llvm::all_of(function->param_types(), CheckType);
    }
    if (auto *type_enum = type->getAsEnumDecl()) {
      return !type_enum->isInStdNamespace() ||
             type_enum->getName() != "io_errc" || Found();
    }
    auto *record = type->getAsCXXRecordDecl();
    return !record || CheckRecord(record);
  }

  static bool IsPosition(const clang::CXXRecordDecl *record) {
    return record->isInStdNamespace() && record->getIdentifier() &&
           record->getName() == "fpos";
  }

  static bool CheckRecord(const clang::CXXRecordDecl *record) {
    auto *parent = llvm::dyn_cast<clang::CXXRecordDecl>(record->getParent());
    if (!(parent ? parent : record)->isInStdNamespace() ||
        !record->getIdentifier()) {
      return true;
    }
    auto *spec =
        clang::dyn_cast<clang::ClassTemplateSpecializationDecl>(record);
    if (spec && IsPosition(spec) &&
        spec->getTemplateArgs()[0].getAsType()->isBuiltinType()) {
      return Found();
    }
    // Those of a member of ios_base, such as failure, too.
    if (kLibraryOnly.contains(record->getName()) ||
        (IsStreamClass(record) && !IsOfChar(record)) ||
        (parent && parent->getIdentifier() &&
         ((IsStreamClass(parent) && record->getName() != "Init") ||
          kLibraryOnly.contains(parent->getName())))) {
      return Found();
    }
    return true;
  }
};
} // namespace

bool UsesStreamLibrary() { return uses_library; }

bool NeedsStreamLibrary() { return needs_library; }

void SelectStreamLibrary() {
  uses_library = true;
  needs_library = false;
}

void RequireStreamLibrary() { needs_library = !uses_library; }

bool IsStreamClass(const clang::CXXRecordDecl *record) {
  return record->isInStdNamespace() && record->getIdentifier() &&
         kStreams.contains(record->getName());
}

bool HasStreamRules(llvm::StringRef dir) {
  return dir == "fstream" || dir == "iomanip" || dir == "iostream" ||
         dir == "sstream";
}

void CollectStreamUses(clang::ASTContext &ctx) {
  if (ctx.getLangOpts().CPlusPlus && !uses_library) {
    StreamUseVisitor().TraverseDecl(ctx.getTranslationUnitDecl());
  }
}
} // namespace cpp2rust
