#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>
#include <clang/AST/Decl.h>
#include <clang/AST/DeclCXX.h>
#include <clang/AST/Expr.h>
#include <clang/AST/Mangle.h>
#include <clang/AST/StmtCXX.h>
#include <clang/AST/Type.h>
#if __has_include(<clang/Basic/BuiltinTraits.h>)
#include <clang/Basic/BuiltinTraits.h>
#else
#include <clang/Basic/TypeTraits.h>
#endif
#include <llvm/ADT/APSInt.h>
#include <llvm/ADT/STLFunctionalExtras.h>

#include <optional>
#include <span>
#include <string>
#include <string_view>
#include <tuple>
#include <unordered_map>
#include <unordered_set>
#include <vector>

#include "converter/symbols.h"
#include "converter/translation_rule.h"
#include "logging.h"

namespace clang {
class Sema;
} // namespace clang

namespace cpp2rust {

class Converter;

bool IsBuiltinConstantP(const clang::Expr *expr);

// The type of a function, which takes nothing if it is without a prototype.
const clang::FunctionProtoType *GetPrototype(const clang::ASTContext &ctx,
                                             clang::QualType type);

// The same for a function, with the parameters of an old definition.
const clang::FunctionProtoType *
GetPrototype(const clang::FunctionDecl *function);

bool IsGlobalVar(const clang::VarDecl *decl);

// Whether the variable is a constant of a class of the library that isn't
// translated, such as std::integral_constant<int, 1>::value. It is declared if
// the program refers to it.
bool IsLibraryConstant(const clang::VarDecl *decl);
const clang::APValue *GetLibraryConstantValue(const clang::VarDecl *decl);

bool IsGlobalVar(const clang::Expr *expr);

bool IsRustConstEvaluableExpr(const clang::Expr *expr);

std::string GetEscapedCharLiteral(char character);

std::string GetAssertMessageAsString(const clang::Expr *expr,
                                     const clang::ASTContext &ctx);

bool IsComparisonWithNullOp(const clang::BinaryOperator *expr);

bool IsInMainFile(const clang::Decl *decl);

bool IsUnionArrayMember(const clang::Expr *base);

clang::Expr *SubscriptedArray(clang::Expr *base);

bool IsStringLiteralExpr(const clang::Expr *expr);

bool IsCodeUnitStringLiteral(const clang::StringLiteral *expr);

bool IsUserDefinedDecl(const clang::Decl *decl);

// Whether decl is the union that std::aligned_storage gives, or a member of it,
// which has no translation rule, as its size is part of its type.
bool IsAlignedStorage(const clang::Decl *decl);

// A RecursiveASTVisitor visits the specializations of a class template at its
// first declaration. Calls fn, until it returns false, on those of a template
// that decl defines, if that first declaration is in a system header.
bool ForEachHiddenSpecialization(clang::Decl *decl,
                                 llvm::function_ref<bool(clang::Decl *)> fn);

bool IsAbstractUserClass(const clang::RecordDecl *decl);

// Base classes with state are fields of the Rust struct of a class (__base,
// __base_1, ...). They are fields that only the converter knows about: the AST
// of the class doesn't have them.

// Forgets the fields of the bases, which may have changed.
void ResetBaseFields();

// Forgets what is known about the declarations of the previous translation
// unit. Those of the next one may have the same addresses.
void ForgetDeclarations();

// Whether a base needs no field: an abstract class, which is a trait, or an
// empty library class.
bool IsBaseWithoutState(const clang::CXXRecordDecl *base);

// The base that field holds, or null for a field that the class declares.
const clang::CXXBaseSpecifier *GetBaseOfField(const clang::FieldDecl *field);

// A class with virtual bases has a field with storage for each of them, which
// is only used by a complete object, and a pointer to the base, which is in the
// storage of the complete object that the object is a base of.
std::vector<clang::FieldDecl *>
GetVirtualBaseFields(const clang::CXXRecordDecl *decl);

// Whether objects of a class have the virtual bases of a class more than once,
// unlike in C++, as each such class has storage for them.
bool HasStorageOfVirtualBases(const clang::CXXRecordDecl *record);

// The pointer to the virtual base that field holds, or null for other fields.
clang::FieldDecl *GetVirtualBasePointer(const clang::FieldDecl *field);

// Whether the virtual base that field holds is one of the bases that its class
// names.
bool IsDirectBase(const clang::FieldDecl *field);

// The class whose struct has field.
const clang::CXXRecordDecl *GetRecordOfField(const clang::FieldDecl *field);

// The field of decl that holds base, or null if the base has no state.
clang::FieldDecl *GetBaseField(const clang::CXXRecordDecl *decl,
                               const clang::CXXBaseSpecifier *base);

// The fields that hold the bases of decl, and then those that it declares, in
// the order of their construction.
std::vector<clang::FieldDecl *> GetAllFields(const clang::RecordDecl *decl);

// The alignment that the packed attribute, or #pragma pack, gives to the fields
// of a struct that would have a larger one.
std::optional<uint64_t> GetPackedAlignment(const clang::RecordDecl *decl);

// Whether objects of a class have a pointer to a virtual table in C++, but not
// in Rust, as no call needs it.
bool OmitsVPtr(const clang::RecordDecl *decl);

// The alignment of a type in bits, which for a packed struct is that of its
// packing, as a struct in Rust can't be aligned to more, too.
uint64_t GetRustAlignment(const clang::ASTContext &ctx, clang::QualType type);

// The alignment that the types of the fields give to a record in Rust, where
// that of bit-fields doesn't count.
uint64_t GetFieldAlignment(const clang::RecordDecl *decl);

// Whether expr is in a packed struct, and may not have the alignment of its
// type, so that there are no references to it in Rust.
bool IsUnalignedPlace(const clang::ASTContext &ctx, const clang::Expr *expr);

// The alignment of a variable, in bytes, if it is larger than that of its type
// in Rust.
std::optional<uint64_t> GetExtraAlignment(const clang::VarDecl *decl);

// The bytes of adjacent bit-fields, and of the padding between them, or only of
// the padding before a field with an alignment of its own.
struct BitStorage {
  std::string name;
  // In bytes, in the record.
  uint64_t offset;
  uint64_t size;
  // The first bit-field with a name, or the field that follows if none has one,
  // or null.
  const clang::FieldDecl *before;
};

// The storage of the bit-fields of a struct, in order, or that of each of a
// union.
std::vector<BitStorage> GetBitStorages(const clang::RecordDecl *decl);

// The offset of a field, which may hold a base, in the C++ layout of its class.
uint64_t GetFieldByteOffset(const clang::FieldDecl *field);

// The size of the objects of a type: that in C++, unless they have storage for
// virtual bases.
uint64_t GetByteSize(clang::ASTContext &ctx, clang::QualType type);

// The fields that lead from the derived class to the base class of a cast
// between them. Empty if a base on the way has no field.
using BasePath = std::vector<clang::FieldDecl *>;
BasePath GetBasePath(const clang::CastExpr *expr);

// The temporary that a reference to expr binds to, or null. A reference to a
// base class of a temporary binds to a part of it instead.
clang::Expr *GetBoundTemporary(clang::Expr *expr);

// The path from decl to its base, or the first one if there are more.
BasePath GetPathToBase(const clang::CXXRecordDecl *decl,
                       const clang::CXXRecordDecl *base);

// Classes with virtual methods are translated in one of two ways. If a
// hierarchy only has abstract classes without state, and classes that derive
// from a single one of them, the abstract classes are traits. The methods of
// the classes of any other hierarchy are called through virtual tables:
// each class that introduces virtual methods has a pointer to a table with
// them, __vptr, which the constructors of the derived classes set.

// Finds the hierarchies of a translation unit. The translation of a hierarchy
// depends on all the translation units that use it, so they must all be given
// to this function before any is converted.
void CollectHierarchies(clang::ASTContext &ctx);

bool UsesVTable(const clang::CXXRecordDecl *decl);

// Whether a class of the program is derived from the polymorphic class.
bool IsPolymorphicBase(const clang::CXXRecordDecl *decl);

// The method that a virtual call of method, of a virtual base of decl, calls
// for an object of class decl.
const clang::CXXMethodDecl *
GetFinalOverrider(const clang::CXXRecordDecl *decl,
                  const clang::CXXMethodDecl *method);

// Whether method is called through a trait.
bool IsTraitMethod(const clang::CXXMethodDecl *method);

// Whether decl introduces virtual methods, and has a virtual table pointer.
bool HasVPtr(const clang::CXXRecordDecl *decl);

bool IntroducesVirtualDestructor(const clang::CXXRecordDecl *decl);

// Whether delete calls the destructor of an object of decl through its virtual
// table.
bool HasVirtualDelete(const clang::CXXRecordDecl *decl);

// The paths to the bases of decl that have a virtual table pointer, and an
// empty path if decl has one, in the order of their construction. Those to
// virtual bases are only a part of complete objects.
std::vector<BasePath> GetVPtrPaths(const clang::CXXRecordDecl *decl,
                                   bool complete = true);

// The first declaration of a virtual method, whose class has it in its virtual
// table.
const clang::CXXMethodDecl *
GetIntroducingMethod(const clang::CXXMethodDecl *method);

// The method that decl, without its bases, overrides method with, or null.
const clang::CXXMethodDecl *GetOverrider(const clang::CXXRecordDecl *decl,
                                         const clang::CXXMethodDecl *method);

bool IsLibraryOnlySpecialization(
    const clang::ClassTemplateSpecializationDecl *decl);

bool IsLibraryOnlySpecialization(const clang::FunctionDecl *decl);

// The value of a constant of the library, such as a static member of a class or
// a call of a constexpr function like std::numeric_limits<T>::epsilon(), if
// expr is one that has no translation rule.
std::optional<clang::APValue> GetLibraryConstant(clang::ASTContext &ctx,
                                                 const clang::Expr *expr);

bool ExprHasUserDefinedDecl(const clang::Expr *expr);

const clang::NamedDecl *GetFoundMemberDecl(const clang::MemberExpr *expr);

bool IsUnsignedArithOp(const clang::BinaryOperator *expr);

// Whether each access of an object of the type is observable, and copies it.
bool IsVolatileScalar(clang::QualType type);

// The type of the value of an _Atomic type, or type itself.
clang::QualType GetAtomicValueType(clang::QualType type);

// The member that expr is, or that it names if it is a structured binding.
clang::MemberExpr *GetMemberExpr(clang::Expr *expr);

// Whether field is a bit-field with fewer bits than its type, whose translation
// is a field of the type.
bool IsTruncatedBitField(const clang::ASTContext &ctx,
                         const clang::FieldDecl *field);

// Whether value is a constant that the bit-field can represent.
bool FitsBitField(const clang::ASTContext &ctx, const clang::FieldDecl *field,
                  const clang::Expr *value);

llvm::APSInt GetIntegerLiteralValue(const clang::ASTContext &ctx,
                                    const clang::IntegerLiteral *expr,
                                    const clang::QualType *type,
                                    bool char_is_signed);

bool IsMut(clang::QualType qual_type);

bool RustSizeDivergesFromC(clang::QualType qt);

std::vector<const clang::FieldDecl *>
GetFieldPath(const clang::ValueDecl *member);

bool IsMutatingCall(const clang::CallExpr *expr);

// The method of a prefix or postfix increment or decrement, or nullptr if
// opcode is neither.

// Calls fn on the methods of decl and on the instantiations of its method
// templates.
void ForEachMethod(const clang::CXXRecordDecl *decl,
                   llvm::function_ref<void(clang::CXXMethodDecl *)> fn);

void ForEachTemplateInstantiatedMethod(
    const clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXMethodDecl *)> fn);

const char *GetIncDecMethod(clang::UnaryOperatorKind opcode);

bool IsOverloadedMethod(const clang::CXXMethodDecl *decl);

unsigned GetMethodIndex(const clang::CXXMethodDecl *decl);

const char *GetCopyOrMoveName(const clang::CXXMethodDecl *method);

bool CanUseCopyOrMoveName(const clang::CXXMethodDecl *decl,
                          const std::string &name);

struct RecordTraitSpelling {
  const char *signature = nullptr;
  const char *receiver = nullptr;
};

// A trait of libcc2rs that C++ classes implement, which has the same name in
// both models.
struct RecordTrait {
  const char *method;
  const char *name;
  RecordTraitSpelling refcount;
  RecordTraitSpelling unsafe;
};

inline constexpr RecordTrait kCopyAssignable{
    "copy_assign",
    "CopyAssignable",
    {"fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> "
     "LvalueRef<Self>",
     "this.clone()"},
    {"unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) "
     "-> LvalueRef<Self>",
     "this"}};
inline constexpr RecordTrait kMoveAssignable{
    "move_assign",
    "MoveAssignable",
    {"fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> "
     "LvalueRef<Self>",
     "this.clone()"},
    {"unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> "
     "LvalueRef<Self>",
     "this"}};
inline constexpr RecordTrait kDestructible{
    "destroy",
    "Destructible",
    {"fn destroy(this: LvalueRef<Self>)", "this.clone()"},
    {"unsafe fn destroy(this: LvalueRef<Self>)", "this"}};
inline constexpr RecordTrait kTriviallyDefaultConstructible{
    nullptr, "TriviallyDefaultConstructible"};
inline constexpr RecordTrait kTriviallyDestructible{nullptr,
                                                    "TriviallyDestructible"};
inline constexpr RecordTrait kTriviallyCopyable{nullptr, "TriviallyCopyable"};
inline constexpr RecordTrait kTrivial{nullptr, "Trivial"};
inline constexpr RecordTrait kMemberwise{nullptr, "Memberwise"};

const RecordTrait *GetRecordTrait(const clang::CXXMethodDecl *method);

const RecordTrait *GetMethodTrait(const clang::FunctionDecl *decl);

bool SatisfiesStdConcept(clang::Sema &sema, llvm::StringRef name,
                         llvm::ArrayRef<clang::QualType> types);

// Whether method is a C++ defaulted copy or move assignment that is translated
// as a memberwise derive of its trait, rather than from its body.
bool IsDerivedCopyOrMove(const clang::CXXMethodDecl *method);

// The trait methods of the members of decl that IsDerivedCopyOrMove.
std::vector<const char *> GetDerivedCopyOrMoves(const clang::RecordDecl *decl);

bool IsUserDefinedCopyConstructor(const clang::CXXConstructorDecl *ctor);

bool IsConvertibleCopyOrMoveConstructor(const clang::CXXConstructorDecl *ctor);

// Whether ctor, a copy constructor, is translated: it is user-written, or it is
// defaulted and copies a field with a translated copy constructor.
bool IsConvertibleCopyConstructor(const clang::CXXConstructorDecl *ctor);

// Whether ctor is a defaulted default constructor that is translated, as it
// is not trivial.
bool IsConvertibleDefaultConstructor(const clang::CXXConstructorDecl *ctor);

bool IsDefaultedMoveConstructor(const clang::CXXConstructorDecl *ctor);

bool IsConvertibleMoveConstructor(const clang::CXXConstructorDecl *ctor);

bool MovesRuleArg(clang::Expr *expr, unsigned arg_idx, clang::Expr *arg,
                  TranslationRule::Access access);

// Whether decl has a move constructor converted to a move_from method.
bool HasMoveFromConstructor(const clang::RecordDecl *decl);

bool MovesFromArg(clang::Expr *expr, unsigned arg_idx, clang::Expr *arg);

void ForEachConvertingConstructor(
    clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXConstructorDecl *)> fn);

bool IsImplicitConversionOperator(const clang::CXXMethodDecl *method);

bool HasImplicitConversions(const clang::RecordDecl *decl);

bool IsConvertibleMoveAssignment(const clang::CXXMethodDecl *method);

bool IsConvertibleCopyAssignment(const clang::CXXMethodDecl *method);

// Whether decl has a copy assignment operator converted to a copy_assign
// method.
bool HasCopyAssignOperator(const clang::RecordDecl *decl);

// Whether decl has a move assignment operator converted to a move_assign
// method.
bool HasMoveAssignOperator(const clang::RecordDecl *decl);

bool IsConvertibleImplicitMember(const clang::CXXMethodDecl *method);

bool IsConvertedConstructor(const clang::CXXConstructorDecl *decl);

clang::CXXConstructorDecl *
GetUserDefinedCopyConstructor(const clang::RecordDecl *decl);

bool HasCallableCopyConstructor(const clang::RecordDecl *decl);

bool HasDefaultedCopyConstructor(const clang::RecordDecl *decl);

// Whether copying an object of decl runs a copy constructor that the user
// wrote, of decl or of an object in it. Such a type has no Clone: it is copied
// by its copy constructor.
bool HasUserCopyConstructor(const clang::RecordDecl *decl);

// The expression under the implicit casts that don't change its class.
clang::Expr *IgnoreCastsOfSameClass(clang::Expr *expr);

bool IsTriviallyCopyable(const clang::RecordDecl *decl);

// Whether the class has only trivial operations to copy or move it, but its
// copy constructor is deleted.
bool IsTriviallyCopyableButDeleted(const clang::RecordDecl *decl);

bool RecordHasOnlyReferenceFields(const clang::RecordDecl *decl);

bool HasDefaultedCopyAssignment(const clang::RecordDecl *decl);

bool IsRValueConvertingConstructor(const clang::CXXConstructorDecl *ctor);

bool UsesReturnSlot(clang::QualType type);

// Whether the objects of a type may hold their own address, so that a static
// one is constructed where it stays. This only depends on the definition of the
// class, as other translation units may not have that of its constructors.
bool MayHoldOwnAddress(clang::QualType type);

// Whether the arguments of a function are the members of the pair that it
// returns; see rules/pair/library.h.
bool IsPairInPlace(const clang::FunctionDecl *function);

bool RequirementBuildsInStorage(const clang::FunctionDecl *method);

bool IsReturnSlotCall(const clang::Expr *expr);

// Whether expr is a call to a library function whose rule constructs the
// result in storage.
bool IsSlotRuleCall(const clang::Expr *expr);

const clang::InitListExpr *GetSemanticForm(const clang::InitListExpr *list);

bool IsStorageInitList(const clang::InitListExpr *list);

// The name of a label in Rust. Those that a block declares with __label__ may
// have the name of one around it.
std::string GetLabelName(const clang::LabelDecl *label);

// Whether expr is a null pointer that is written as one.
bool IsNullConstant(const clang::Expr *expr);

bool BuildsInStorage(const clang::Expr *expr);

// Whether an expression is the default member initializer of a field, in the
// initializer list of an aggregate, and uses other members of it.
bool IsDefaultInitWithThis(const clang::Expr *expr);

const clang::Expr *
GetTemporaryPlacementInitializer(const clang::ASTContext &ctx,
                                 const clang::Expr *temporary,
                                 clang::QualType type);

bool IsPassThroughConstructor(const clang::CXXConstructorDecl *ctor);

bool MethodNeedsMutableReceiver(const clang::CXXMethodDecl *method);

bool IsConvertibleCXXRecordDecl(const clang::CXXRecordDecl *decl);

bool IsConvertibleCXXMethodDecl(const clang::CXXMethodDecl *decl);

bool IsComparisonOperator(const clang::FunctionDecl *fn);

void DefineImplicitMembers(clang::Sema &sema, clang::CXXRecordDecl *decl);

// The construction of the base of ctor, which inherits the constructor of the
// base, with the parameters of ctor.
clang::Expr *BuildInheritedConstruct(clang::Sema &sema,
                                     clang::CXXConstructorDecl *ctor,
                                     clang::CXXInheritedCtorInitExpr *init);

bool IsEmittableMethod(clang::CXXMethodDecl *method);

bool IsMethodOnPtr(const clang::CXXMethodDecl *method);

// The type of the object parameter of the functions that a pointer to a member
// function points to, a reference.
clang::QualType
GetMemberFunctionObjectType(clang::ASTContext &ctx,
                            const clang::MemberPointerType *type);

// A pointer to a member function as one to a function that takes the object as
// its first parameter.
clang::QualType
GetMemberFunctionAsPointer(clang::ASTContext &ctx,
                           const clang::MemberPointerType *type);

// Whether the callee of a call is a pointer to a member function.
bool IsMemberFunctionCallee(const clang::Expr *callee);

bool IsFunctionPointer(clang::QualType type);

bool TakesReferenceReceiver(const clang::CXXMethodDecl *method);

bool IsConvertibleFunctionDecl(const clang::FunctionDecl *decl);

bool IsStdDecl(const clang::NamedDecl *decl, llvm::StringRef name);

bool IsCDecl(const clang::NamedDecl *decl, llvm::StringRef name);

bool IsInitExprOfStringLiteral(const clang::InitListExpr *expr);

bool IsLiteral(const clang::Expr *expr);

// Whether the cast is of a null pointer constant of C, ((void *)0), to a
// pointer to a function.
bool IsNullFunctionPointer(const clang::CastExpr *cast);

std::vector<clang::CXXConstructorDecl *>
GetTemplateInstantiatedCtors(clang::CXXRecordDecl *decl);

unsigned GetNumberOfConvertingCtors(clang::CXXRecordDecl *decl);

unsigned GetCtorIndex(clang::CXXConstructorDecl *ctor);

unsigned GetDeclaredCtorIndex(const clang::CXXConstructorDecl *ctor);

bool IsReferenceToObject(clang::QualType type);

std::optional<std::string> GetInitMethod(const clang::FunctionDecl *decl);

clang::CXXConstructorDecl *
GetConvertedCopyOrMoveConstructor(const clang::CXXRecordDecl *decl,
                                  bool is_move);

clang::CXXConstructorDecl *
GetUserDefinedDefaultConstructor(const clang::CXXRecordDecl *decl);

clang::CXXConstructorDecl *
GetConvertedDefaultConstructor(const clang::RecordDecl *decl);

bool HasUsableDefaultArg(const clang::ParmVarDecl *param);

std::string GetFileName(const clang::Decl *decl);

unsigned GetLineNumber(const clang::Decl *decl);

unsigned GetColumnNumber(const clang::Decl *decl);

unsigned GetArraySize(clang::QualType array_type);

void SetMangleContext(clang::MangleContext *context);

// The names of a function or variable that is not local.
Symbol GetSymbol(const clang::ValueDecl *decl);

clang::MangleContext *GetMangleContext();

std::string GetID(const clang::Decl *decl);

// The Rust name of decl, a type or a method, given the one that it is spelled
// as in C++. The types that are local to the instances of a function template,
// such as its lambdas, are spelled alike, and so are the templates over them.
std::string GetDistinctName(std::string name, const clang::NamedDecl *decl);
std::string GetMethodID(const clang::CXXMethodDecl *decl);

void EscapeRustKeyword(std::string &name);

std::string GetNamedDeclAsString(const clang::NamedDecl *decl);

std::string DisambiguateAnonymousTag(const clang::TagDecl *tag);

clang::QualType GetTypeForDecl(clang::ASTContext &ctx,
                               const clang::NamedDecl *decl);

bool HasFunctionParameterPack(const clang::FunctionDecl *decl);

const char *AccessSpecifierAsString(clang::AccessSpecifier spec);

template <class T> llvm::SmallString<16> GetNumAsString(const T &num) {
  llvm::SmallString<16> small_string;
  num.toString(small_string, 10, false);
  return small_string;
}

std::string GetNumAsString(llvm::APFloat value);

clang::QualType GetReturnTypeOfFunction(const clang::CallExpr *expr);

const char *GetOverloadedOperator(const clang::FunctionDecl *decl);

std::string GetFunctionBaseName(const clang::FunctionDecl *decl);

void ToIdentifier(std::string &name);

// Whether record has a method with the given identifier.
bool HasMethodNamed(const clang::CXXRecordDecl *record, llvm::StringRef name);

bool IsImplicitAssignmentCall(const clang::CallExpr *expr);
bool IsUserOperatorCall(const clang::CXXOperatorCallExpr *expr);

const clang::CXXRecordDecl *AsLambdaClass(clang::QualType type);

const clang::CXXMethodDecl *AsLambdaOperatorCall(const clang::FunctionDecl *fn);

void ForEachLambdaCallOperator(
    const clang::CXXRecordDecl *decl,
    llvm::function_ref<void(clang::CXXMethodDecl *)> fn);

clang::CXXMethodDecl *AsLambdaCallOperator(const clang::CXXMethodDecl *method);

unsigned GetLambdaSpecializationIndex(const clang::FunctionDecl *call_operator);

const clang::LambdaCapture *AsLambdaCapture(const clang::FieldDecl *field);

bool IsLambdaCopyOrMoveConstructor(const clang::CXXConstructorDecl *ctor);

bool LambdaNeedsDestruction(const clang::CXXRecordDecl *decl);

clang::Expr *AsLambdaUncapturedConstant(const clang::FunctionDecl *fn,
                                        clang::DeclRefExpr *expr);

// The field of a lambda with the variable or structured binding that an
// expression in its body refers to, or null if it doesn't capture it.
const clang::FieldDecl *AsLambdaCaptureField(const clang::FunctionDecl *fn,
                                             const clang::Expr *expr);

const clang::FieldDecl *AsLambdaCaptureThis(const clang::FunctionDecl *fn);

clang::QualType GetPassedParamType(const clang::ASTContext &ctx,
                                   clang::QualType type);

clang::QualType GetConvertedVarType(const clang::ValueDecl *decl);

clang::QualType GetDeclRefType(const clang::FunctionDecl *fn,
                               const clang::Expr *expr,
                               const clang::ValueDecl *decl);

clang::CXXDestructorDecl *
GetUserDefinedDestructor(const clang::CXXRecordDecl *decl);

bool IsConvertedDestructor(const clang::CXXDestructorDecl *dtor);

// A copy assignment operator that the user wrote but that isn't a
// CopyAssignable method, as it takes its argument by value or doesn't return a
// reference. CopyAssignable, and MoveAssignable if WrapsMoveAssignment, call
// it.
const clang::CXXMethodDecl *
GetWrappedCopyAssignment(const clang::CXXRecordDecl *decl);

bool WrapsCopyAssignment(const clang::CXXRecordDecl *decl);
bool WrapsMoveAssignment(const clang::CXXRecordDecl *decl);

bool ImplementsRecordTrait(const clang::RecordDecl *decl,
                           const RecordTrait &trait);

bool TypeNeedsDestruction(clang::QualType type);

// The fields of decl that need destruction, in the order they are destroyed.
std::vector<const clang::FieldDecl *>
FieldsToDestroy(const clang::CXXRecordDecl *decl);

// The parameters of the definition of decl if there is one, as their names
// may differ from those of the declaration.
llvm::ArrayRef<clang::ParmVarDecl *>
DefinitionParameters(const clang::FunctionDecl *decl);

clang::Expr *ToAddrOf(clang::ASTContext &ctx, clang::Expr *expr);

clang::ConditionalOperator *
MakeConditionalAddrOf(clang::ASTContext &ctx, clang::ConditionalOperator *expr);

// `*ptr`
/// `new type(init)`.
clang::CallExpr *MakeCall(clang::ASTContext &ctx, clang::FunctionDecl *function,
                          llvm::ArrayRef<clang::Expr *> args);

clang::Expr *MakeNew(clang::ASTContext &ctx, clang::QualType type,
                     clang::Expr *init);

clang::Expr *MakeDeref(clang::ASTContext &ctx, clang::Expr *ptr);

clang::CXXConstructExpr *MakeConstructExpr(clang::ASTContext &ctx,
                                           clang::QualType type,
                                           clang::CXXConstructorDecl *ctor,
                                           llvm::ArrayRef<clang::Expr *> args);

clang::CXXConstructExpr *
MakeDefaultConstructExpr(clang::ASTContext &ctx,
                         const clang::CXXRecordDecl *decl,
                         clang::CXXConstructorDecl *ctor);

bool IsPlacementNew(const clang::CXXNewExpr *expr);

// The initializer of a new expression. That of an array is a list, if it is a
// string or in parentheses.
clang::Expr *GetNewInitializer(clang::ASTContext &ctx, clang::CXXNewExpr *expr);

clang::CXXConstructExpr *GetArrayNewElementConstruct(clang::ASTContext &ctx,
                                                     clang::CXXNewExpr *expr);

std::optional<clang::ArrayRef<clang::TemplateArgument>>
GetTemplateArgs(clang::QualType qual_type, clang::Expr *expr = nullptr);

clang::Expr *GetCallObject(clang::CallExpr *expr);

clang::Expr *GetCallee(clang::CallExpr *expr);

std::unordered_set<const clang::ValueDecl *>
GetAllVars(const clang::Stmt *stmt);

// The variables with static storage that code refers to.
class GlobalDependencies {
public:
  // Calls f with those of stmt, and with those of the functions of the program
  // that it refers to.
  void ForEach(const clang::Stmt *stmt, bool in_functions,
               llvm::function_ref<void(const clang::VarDecl *)> f);

private:
  struct Dependencies {
    std::vector<const clang::VarDecl *> globals;
    std::vector<const clang::FunctionDecl *> functions;

    void Add(const clang::Stmt *stmt);
    void AddDecl(const clang::ValueDecl *decl);
  };

  const Dependencies &GetDependencies(const clang::FunctionDecl *function);

  std::unordered_map<const clang::FunctionDecl *, Dependencies> functions_;
};

bool ReferencesVar(const clang::Stmt *stmt, const clang::VarDecl *var);

// Whether expr uses an object of the function it is in: a parameter, a local
// variable that expr doesn't declare, or the object of the method.
bool UsesFunctionState(const clang::Expr *expr);

bool IsAllocaCall(const clang::Stmt *stmt);

// Whether stmt allocates memory that is freed when its function returns.
bool CallsAlloca(const clang::Stmt *stmt);

// The spelling of a Rust type without what doesn't change it.
std::string NormalizeType(std::string type);

// The list in init, of the elements of an array or of the fields of a struct
// that has no bases, if an element may read those of var before it.
const clang::InitListExpr *GetSelfReadingList(const clang::Expr *init,
                                              const clang::VarDecl *var);

// Whether a and b refer to a common variable or field.
bool ReferToCommonVar(const clang::Stmt *a, const clang::Stmt *b);

// Whether two lvalues, reached through the same variable or this, may be the
// same object or one a part of the other, i.e., aren't in different fields.
bool MayOverlapInObject(const clang::ASTContext &ctx, const clang::Expr *a,
                        const clang::Expr *b);

// Whether an lvalue is a variable, *this, or a field or an element in one, that
// is reached without side effects.
bool IsPlaceInObject(const clang::ASTContext &ctx, const clang::Expr *expr);

// Whether stmt refers to a pointer or reference variable or field, through
// which it may access any object.
bool RefersToPointer(const clang::Stmt *stmt);

bool DefaultInitHasSideEffects(const clang::ASTContext &ctx,
                               clang::QualType type);

bool IsTriviallyDefaultConstructible(const clang::RecordDecl *decl);

// The type and the number of the elements of a std::array.
std::optional<std::pair<clang::QualType, uint64_t>>
GetStdArray(clang::QualType type);

// Whether type is a scalar, or a class or array of nothing but those, without a
// destructor, whatever its copies do.
bool IsPlainData(clang::QualType type);

clang::Expr *GetFieldInitializer(const clang::CXXConstructorDecl *ctor,
                                 const clang::FieldDecl *field);

bool HasValueDefaultConstructor(const clang::RecordDecl *decl);

bool ConstructsDefaultValue(const clang::CXXConstructorDecl *ctor);

bool ReferencesThis(const clang::Stmt *stmt);

// Whether evaluating `stmt` reads a value from memory, e.g., a pointer.
bool ReadsMemory(const clang::Stmt *stmt);

// Whether stmt materializes a temporary, which a value may point to.
bool CreatesTemporary(const clang::Stmt *stmt);

bool HasReceiver(clang::Expr *expr);

// Whether type is `T &`, for a T that is not const.
bool IsMutableLvalueReference(clang::QualType type);

std::optional<clang::QualType> GetParamType(clang::Expr *expr,
                                            unsigned arg_idx);

bool IsUserCall(clang::ASTContext &ctx, const clang::Expr *expr);

bool CallCanReturnArg(clang::ASTContext &ctx, clang::Expr *expr,
                      unsigned arg_idx);

std::optional<clang::QualType> GetParamImplicitConvertTarget(clang::Expr *expr,
                                                             unsigned arg_idx);

// Build unified args for a call expression: for member calls, the receiver
// becomes a0 and call args shift to a1, a2, etc. For operator/free calls,
// args are used as-is.
std::vector<clang::Expr *>
BuildUnifiedArgs(clang::Expr *expr, clang::Expr **args, unsigned num_args);

clang::Expr *BuildInitExpr(clang::Sema &sema, clang::QualType type,
                           llvm::ArrayRef<clang::Expr *> args,
                           clang::SourceLocation loc);

bool EvaluateTypeTrait(clang::Sema &sema, clang::TypeTrait kind,
                       llvm::ArrayRef<clang::QualType> types);

bool IsVaListType(clang::QualType type);

bool IsAliasOfInit(clang::ASTContext &ctx, const clang::VarDecl *var);

bool NeedsImplicitScalarCast(clang::ASTContext &ctx, clang::QualType from,
                             clang::QualType to);

clang::QualType GetExprPointee(clang::ASTContext &ctx, const clang::Expr *from,
                               clang::QualType to);

bool NeedsImplicitPointeeCast(Converter &converter, const clang::Expr *from,
                              clang::QualType to);

bool NeedsRefBindingTemp(clang::ASTContext &ctx, const clang::Expr *arg,
                         clang::QualType param_type);

// The type of parameter i of the callee of call, a reference, if its argument
// is bound to it through a temporary.
std::optional<clang::QualType>
GetRefBindingTempType(clang::ASTContext &ctx, const clang::CallExpr *call,
                      unsigned i);

// The value that a transparent union argument is initialized with, or expr.
clang::Expr *IgnoreTransparentUnion(clang::Expr *expr);

// Whether the type is a pointer to functions that take a transparent union.
bool TakesTransparentUnion(clang::QualType function_pointer);

bool IsTypedefMappedType(clang::ASTContext &ctx, clang::QualType type);

std::optional<clang::QualType> GetOperandImplicitConversionTarget(
    clang::ASTContext &ctx, const clang::BinaryOperator *op,
    const clang::Expr *operand, const clang::Expr *sibling);

bool IsBuiltinVaStart(const clang::CallExpr *expr);

bool IsBuiltinVaEnd(const clang::CallExpr *expr);

bool IsBuiltinVaCopy(const clang::CallExpr *expr);

bool IsConstantEvaluatedQuery(const clang::CallExpr *expr);
// Calls visit with the variables that a constant has the addresses of.
void ForEachAddressedVar(
    const clang::APValue &value,
    const std::function<void(const clang::VarDecl *)> &visit);
// Whether the evaluation of an expression may test if it is at compile time.
bool QueriesConstantEvaluation(const clang::Expr *expr);

// The value of a call that is evaluated at compile time, if it may differ from
// that of the function at run time, whose translation is of the latter.
std::optional<clang::APValue> GetCompileTimeResult(const clang::ASTContext &ctx,
                                                   const clang::CallExpr *call);

bool HasConstantEvaluatedInit(const clang::ASTContext &ctx,
                              const clang::VarDecl *decl);

bool IsTransparentStdCall(clang::ASTContext &ctx, const clang::CallExpr *expr);

bool IsStdBitCast(const clang::CallExpr *expr);

const clang::Expr *IgnoreTransparentStdCall(clang::ASTContext &ctx,
                                            const clang::Expr *expr);

// Whether a value of the type, or that of the expression, may be, or hold, a
// pointer or reference.
bool MayReferToObject(clang::QualType type);
bool MayReferToObject(const clang::Expr *expr);

bool IsTemporaryObject(clang::ASTContext &ctx, const clang::Expr *expr);

// Whether expr casts an object or function to a reference to another type.
bool ReinterpretsObject(clang::ASTContext &ctx, const clang::CastExpr *expr);

bool ContainsVAArgExpr(const clang::Stmt *stmt);

clang::Expr *NormalizeToBool(clang::Expr *expr, clang::ASTContext &ctx);

struct SwitchArm {
  std::vector<clang::Stmt *> body;
  llvm::StringRef label;
  clang::SwitchCase *head;
  bool is_default_case;
  bool has_fallthrough;
  // Whether the case is [[unlikely]].
  bool cold = false;
};

std::vector<SwitchArm> AnalyzeSwitchArms(clang::CompoundStmt *body);

// A case label that is not directly in the body of the switch, if any.
const clang::SwitchCase *FindNestedSwitchCase(const clang::SwitchStmt *stmt);

std::string_view Trim(std::string_view s);

void Unwrap(std::string &s, std::string_view prefix, std::string_view suffix);

void ReplaceAll(std::string &str, std::string_view from, std::string_view to);

// The method that casts a pointer to from into a pointer to to when only
// their constness differs, or nullptr if it doesn't.
const char *GetConstCastSuffix(clang::QualType to, clang::QualType from);

} // namespace cpp2rust
