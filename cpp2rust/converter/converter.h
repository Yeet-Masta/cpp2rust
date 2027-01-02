#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <clang/AST/ASTContext.h>
#include <clang/AST/Mangle.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <clang/Sema/Sema.h>
#include <llvm/ADT/SetVector.h>

#include <format>
#include <functional>
#include <initializer_list>
#include <map>
#include <memory>
#include <optional>
#include <set>
#include <string>
#include <type_traits>
#include <unordered_map>
#include <unordered_set>
#include <utility>
#include <vector>

#include "converter/converter_lib.h"
#include "converter/factory.h"
#include "converter/lex.h"
#include "converter/rules/registry.h"
#include "converter/translation_rule.h"
#include "logging.h"

namespace cpp2rust {
class BoxedVars;
class LibraryUses;

inline constexpr const char kDestructorName[] = "destructor";
// The name of the constructor of a record that has one converting constructor.
inline constexpr const char kConstructName[] = "construct";

// Sets var to value while in scope.
template <typename T> class ScopedValue {
  T &var_;
  T saved_;

public:
  ScopedValue(T &var, std::type_identity_t<T> value)
      : var_(var), saved_(std::exchange(var, std::move(value))) {}
  ~ScopedValue() { var_ = std::move(saved_); }
  ScopedValue(const ScopedValue &) = delete;
  ScopedValue &operator=(const ScopedValue &) = delete;
};

// Pushes value onto stack while in scope.
template <typename T> class ScopedPush {
  std::vector<T> &stack_;

public:
  ScopedPush(std::vector<T> &stack, std::type_identity_t<T> value)
      : stack_(stack) {
    stack_.push_back(std::move(value));
  }
  ~ScopedPush() { stack_.pop_back(); }
  ScopedPush(const ScopedPush &) = delete;
  ScopedPush &operator=(const ScopedPush &) = delete;
};

class Converter : public clang::RecursiveASTVisitor<Converter> {

public:
  explicit Converter(std::string &rs_code, clang::ASTContext &ctx,
                     const char *keyword_unsafe = "unsafe",
                     const char *keyword_mut = keyword::kMut)
      : rs_code_(&rs_code), ctx_(ctx), keyword_unsafe_(keyword_unsafe),
        keyword_mut_(keyword_mut) {
    if (!GetMangleContext()) {
      mangle_context_.reset(ctx.createMangleContext());
      SetMangleContext(mangle_context_.get());
    }
  }

  virtual ~Converter() {
    decl_ids_.insert(main_file_ids_.begin(), main_file_ids_.end());
    if (mangle_context_) {
      SetMangleContext(nullptr);
    }
  }

  Converter(const Converter &) = delete;
  Converter &operator=(const Converter &) = delete;
  Converter(Converter &&) = delete;
  Converter &operator=(Converter &&) = delete;

  void SetSema(clang::Sema &sema) { sema_ = &sema; }

  void SetRequirements(
      const std::vector<RuleRegistry::RequirementImpl> &requirements);

  auto &GetSema() {
    assert(sema_ && "sema_ should already be set");
    return *sema_;
  }

  clang::ASTContext &GetASTContext() { return ctx_; }

  virtual std::string GetUnboxedTypeAsString(clang::QualType qual_type);
  virtual std::string GetUnboxedDefaultAsString(clang::QualType qual_type);

  std::string GetTemplateArgumentAsString(const clang::TemplateArgument &arg);

  std::string GetReferenceMarkerAsString(clang::QualType type);

  const char *GetReferenceMarker(bool is_rvalue) const;

  const char *GetParameterObjectMarker() const;

  std::string GetCvObjectAsString(clang::QualType object);

  std::string GetParameterObjectType(clang::QualType type);

  std::string GetConstructorArgType(const clang::ParmVarDecl *param);

  virtual std::string GetParamTypeAsString(const clang::ParmVarDecl *param);

  virtual std::string CollapseReference(std::string_view result,
                                        clang::QualType referred,
                                        bool is_place);

  bool VisitRecoveryExpr(clang::RecoveryExpr *expr);
  bool VisitExprWithCleanups(clang::ExprWithCleanups *expr);

  bool VisitCXXBindTemporaryExpr(clang::CXXBindTemporaryExpr *expr);

  bool VisitCastExpr(clang::CastExpr *expr);
  bool VisitMaterializeTemporaryExpr(clang::MaterializeTemporaryExpr *expr);

  virtual void EmitFilePreamble();

  // Converts the functions and variables that the program uses, but that this
  // translation unit doesn't define, for EmitUndefined.
  void DeclareUndefined();
  // Emits the ones of them that no translation unit defined.
  static void EmitUndefined(std::string &out);
  static void EmitOpaqueRecords(Model model, std::string &out);
  static void EmitGlobalInits(Model model, std::string &out);

  static void EmitDeferredImpls(std::string &out);
  static void EmitRecursionLimit(std::string &out);
  static void EmitUndefinedRecordTraits(Model model, std::string &out);

  virtual bool VisitBuiltinType(clang::BuiltinType *type);

  virtual bool VisitRecordType(clang::RecordType *type);

  bool VisitEnumType(clang::EnumType *type);

  virtual bool VisitConstantArrayType(clang::ConstantArrayType *type);

  virtual bool VisitVariableArrayType(clang::VariableArrayType *type);

  virtual bool VisitIncompleteArrayType(clang::IncompleteArrayType *type);

  virtual bool VisitReferenceType(clang::ReferenceType *type);

  virtual bool VisitPointerType(clang::PointerType *type);

  bool VisitMemberPointerType(clang::MemberPointerType *type);

  virtual std::string
  ConvertFunctionPointerType(const clang::FunctionProtoType *proto);

  // The types of the parameters of a function, and of the storage of its
  // result before them, if it takes it.
  virtual std::vector<std::string>
  GetFunctionPointerParamTypes(const clang::FunctionProtoType *proto);

  virtual bool VisitDecayedType(clang::DecayedType *type);

  bool VisitAtomicType(clang::AtomicType *type);

  virtual bool VisitComplexType(clang::ComplexType *type);

  virtual bool VisitVectorType(clang::VectorType *type);

  bool VisitExtVectorElementExpr(clang::ExtVectorElementExpr *expr);

  bool VisitShuffleVectorExpr(clang::ShuffleVectorExpr *expr);

  bool VisitConvertVectorExpr(clang::ConvertVectorExpr *expr);

  void ConvertVectorInitList(clang::InitListExpr *expr);

  bool ConvertVectorOperator(clang::BinaryOperator *expr);

  bool ConvertVectorCast(clang::CastExpr *expr);

  bool VisitBitIntType(clang::BitIntType *type);

  virtual bool VisitTypedefType(clang::TypedefType *type);

  virtual bool VisitUsingType(clang::UsingType *type);

  virtual bool VisitTranslationUnitDecl(clang::TranslationUnitDecl *decl);

  virtual bool VisitFunctionDecl(clang::FunctionDecl *decl);

  virtual void EmitFunctionPreamble(clang::FunctionDecl *decl);

  virtual std::string GetReferredObjectPointer(std::string_view reference,
                                               clang::QualType type);

  virtual void ConvertFunctionBody(clang::FunctionDecl *decl);

  // Translates the block, or a statement on its own that a jump enters.
  void ConvertGotoBlock(clang::Stmt *body);
  // The body of a function that calls setjmp, which is executed again from the
  // statement that did when longjmp is called.
  void ConvertJumpFrame(
      clang::Stmt *block, llvm::ArrayRef<const clang::LabelDecl *> labels,
      llvm::function_ref<void(llvm::function_ref<void()>)> convert_blocks);

  // Starts the next block of the goto_block.
  void StartBlock(std::string_view label);
  // Translates stmt to blocks of the goto_block, if a jump enters it.
  void ConvertFlat(clang::Stmt *stmt);
  // The objects declared in stmt are destroyed after it.
  void ConvertFlatScope(clang::Stmt *stmt);
  // Destroys the hoisted objects that were declared after the first count ones,
  // which stay in scope until EndScope.
  void DestroyHoisted(size_t count);
  void EndScope(size_t count);
  void EmitDestroyHoisted(const clang::VarDecl *var);
  // The objects are destroyed before the jump.
  void EmitGoto(std::string_view label,
                llvm::function_ref<void()> destroy_objects);
  void ConvertFlatIf(clang::IfStmt *stmt);
  void ConvertFlatLoop(clang::Stmt *init, clang::DeclStmt *cond_var,
                       clang::Expr *cond, clang::Expr *inc, clang::Stmt *body,
                       bool tests_first);
  void ConvertFlatSwitch(clang::SwitchStmt *stmt);
  // Jumps to the label if cond is false.
  void EmitJumpUnless(clang::Expr *cond, std::string_view label);
  std::string NewLabel() { return std::format("__l{}", num_labels_++); }

  void ConvertGoto(const clang::LabelDecl *label);

  void ConvertBody(clang::Stmt *body);

  void ConvertBodyStmts(clang::Stmt *body);
  void ConvertBodyStmt(clang::Stmt *stmt);

  void EmitHoistedDecls(clang::Stmt *body);

  // Declares decl ahead of its initialization, with a default value.
  void EmitHoistedDecl(clang::VarDecl *decl);

  virtual bool VisitFunctionTemplateDecl(clang::FunctionTemplateDecl *decl);
  bool VisitVarTemplateDecl(clang::VarTemplateDecl *decl);

  virtual bool VisitVarDecl(clang::VarDecl *decl);
  virtual bool LazyStaticInit() const { return true; }
  virtual std::string ForceGlobalInit(const clang::VarDecl *decl);
  // Whether the initializer of a variable with static storage refers to the
  // variable, possibly through those of others that are converted already.
  bool InitRefersToItself(const clang::VarDecl *decl);
  // Such a variable is zero until its initializer stores its value.
  void ConvertSelfReferentialGlobal(clang::VarDecl *decl);
  std::string ConvertSelfReferentialInit(clang::VarDecl *decl);
  virtual std::string GetGlobalObject(const clang::VarDecl *decl);
  virtual std::string ConvertStaticStorage(const clang::VarDecl *decl);

  // The statement that initializes a static local variable when its declaration
  // is passed, unless it can as well be initialized when it is used.
  virtual void ConvertStaticLocalInit(clang::VarDecl *decl);
  bool HasStaticGuard(const clang::VarDecl *decl) const;
  void ConvertStaticGuard(const clang::VarDecl *decl);

  // The value of a static variable, and its type.
  void ConvertStaticValue(clang::VarDecl *decl);
  std::string GetStaticType(const clang::VarDecl *decl);

  // Whether the initializer gives elements to a flexible array member, which
  // isn't a part of the type.
  bool HasFlexibleInit(const clang::VarDecl *decl) const;

  // The type and value of the storage of such a variable.
  std::string GetFlexibleStorage(std::string_view type,
                                 const clang::VarDecl *decl);

  // The elements that were left out of the value, and their offset.
  struct FlexibleInit {
    clang::Expr *elements;
    uint64_t offset;
  };
  std::optional<FlexibleInit> flexible_init_;

  // The alignment that the storage of the variable adds, if any.
  std::optional<uint64_t> GetStorageAlignment(const clang::VarDecl *decl);

  // The place that a local variable is at.
  std::string GetVarPlace(const clang::VarDecl *decl);

  // The type that constructs a static object when it is used first. decl is
  // null for a temporary.
  std::string_view GetLazyStaticType(const clang::VarDecl *decl) const;

  // Whether the object is initialized in memory that is allocated for it, as it
  // is too large for the stack.
  bool IsLargeStatic(const clang::VarDecl *decl) const;
  void InitializeLargeStatic(clang::VarDecl *decl);

  // A mutable reference to the object.
  // Whether an initializer of a static variable is evaluated in the storage of
  // the variable, instead of one that is moved to it.
  bool ConstructsStaticInPlace(const clang::VarDecl *decl) const;

  // The type of a static variable, and its initializer in such a place.
  virtual std::string StaticPlaceType(clang::QualType type);
  virtual void ConvertStaticInPlace(clang::VarDecl *decl);
  // The value of a static object that is constructed where it stays.
  virtual void ConstructStaticInPlace(clang::QualType type,
                                      const clang::Expr *placement);

  std::string GetLazyStatic(std::string_view name, const clang::VarDecl *decl);

  // Returns whether the declaration also destroys decl at the end of its scope.
  bool ConvertVarDecl(clang::VarDecl *decl);

  void EmitHoistedInArmAssignment(clang::VarDecl *decl);
  // Assigns the value of an initializer to a variable.
  virtual void EmitVarAssignment(clang::VarDecl *decl, clang::Expr *init);

  void ConvertVarDeclInitializer(clang::VarDecl *decl);
  virtual void ConvertConstantTable(const clang::VarDecl *decl);

  virtual void ConvertGlobalVarDecl(clang::VarDecl *decl);

  virtual bool ConvertVarDeclSkipInit(clang::VarDecl *decl);

  bool VisitRecordDecl(clang::RecordDecl *decl);

  virtual bool VisitCXXRecordDecl(clang::CXXRecordDecl *decl);

  // In Rust, the records in a record are outside of it.
  void ConvertInnerRecords(clang::RecordDecl *decl);

  virtual void EmitRustStructOrUnion(clang::RecordDecl *decl);

  void EmitReprC(clang::RecordDecl *decl);
  void EmitDerives(const clang::RecordDecl *decl);

  virtual void EmitRustUnion(clang::RecordDecl *decl);

  virtual bool EmitsReprCForRecords() const { return true; }

  // Whether the instructions of inline assembly may access any memory.
  virtual bool SupportsAnyAssembly() const { return true; }

  // Whether the struct has no fields but takes memory, as in C++, so that its
  // objects have different addresses. It is given a field, since a struct
  // without any has size 0 in Rust.
  bool HasEmptyField(const clang::RecordDecl *decl) const;

  bool IsEmptyClass(const clang::CXXRecordDecl *decl) const;

  bool IsEmptyBase(const clang::FieldDecl *field) const;

  // Whether the member of a union is emitted as an object, rather than in the
  // bytes that the others share.
  virtual bool IsObjectInUnion(const clang::FieldDecl *field) const;

  bool HasObjectInUnion(const clang::RecordDecl *decl) const;

  static bool IsDerivedToBase(const clang::CastExpr *expr);

  // The expression that ConvertFreshRValue copies.
  const clang::Expr *copied_expr_ = nullptr;

  // CharRustType and CharRustTypeIsSigned should disappear after
  // https://github.com/Cpp2Rust/cpp2rust/issues/246
  virtual const char *CharRustType() const { return "libc::c_char"; }

  virtual bool CharRustTypeIsSigned() const { return true; }

  virtual bool VisitCXXMethodDecl(clang::CXXMethodDecl *decl);

  virtual bool ShouldConvertMethod(const clang::CXXMethodDecl *decl);

  virtual bool ConvertOutOfLineMethod(clang::CXXMethodDecl *decl);

  bool ConvertCXXMethodDecl(clang::CXXMethodDecl *decl);

  std::string GetMethodName(const clang::CXXMethodDecl *decl);

  std::string GetConversionName(const clang::CXXConversionDecl *decl) const;

  virtual std::string GetSelfMaybeWithMut(const clang::CXXMethodDecl *decl);

  std::string GetCtorName(clang::CXXConstructorDecl *decl);

  virtual void ConvertCXXRecordMethods(clang::CXXRecordDecl *decl);

  virtual void ConvertLateInstantiatedMethods(clang::CXXRecordDecl *decl);

  virtual void ConvertTemplateInstantiatedCtors(clang::CXXRecordDecl *decl);

  // Whether the body of a destructor returns, or has objects to destroy.
  bool LeavesDestructorBody(const clang::Stmt *stmt) const;
  std::string DestroyMembers(const clang::CXXRecordDecl *decl);

  // Conversions of pointers and references between the classes of a
  // hierarchy, through the fields that hold the bases (see GetAllFields).
  bool ConvertHierarchyCast(clang::CastExpr *expr);
  void ConvertDynamicCast(clang::CXXDynamicCastExpr *expr);

  // An access to the base at path of object, which is a pointer if is_arrow.
  clang::Expr *BuildBaseAccess(clang::Expr *object, bool is_arrow,
                               clang::QualType type,
                               llvm::ArrayRef<clang::FieldDecl *> path);

  // Makes an access to an inherited member of the object that a pointer points
  // to, or of this, go through the field that holds the base.
  void ResolveBaseObject(clang::MemberExpr *expr);

  static bool IsNeverNull(const clang::Expr *expr);

  std::string GetBaseFieldPath(llvm::ArrayRef<clang::FieldDecl *> path);

  // An index in the member of an offsetof.
  std::string ConvertOffsetIndex(clang::Expr *index);

  // The pointer that object, a pointer, has to its virtual base in field.
  virtual std::string GetVirtualBase(const std::string &object,
                                     const clang::FieldDecl *field);
  // The storage of a member of a pair, given that of the pair.
  virtual std::string GetPairMemberReceiver(const std::string &pair,
                                            unsigned index);
  void EmitNotAssigned(const clang::FieldDecl *field);
  void ConstructBase(const clang::CXXRecordDecl *record,
                     const clang::FieldDecl *field, clang::Expr *init,
                     const std::string &receiver);
  virtual std::string ConvertUpcast(std::string ptr, clang::QualType type,
                                    llvm::ArrayRef<clang::FieldDecl *> path);
  virtual std::string ConvertDowncast(std::string ptr, clang::QualType type,
                                      llvm::ArrayRef<clang::FieldDecl *> path,
                                      bool never_null);

  // Virtual tables (see UsesVTable). A class that introduces virtual methods
  // has a struct for its table, whose entries take an object of the class, and
  // a pointer to one, __vptr. Each class has a constant with the table of each
  // of its bases, and a method m_virtual for each virtual method m, which
  // calls the entry of the table of the object.
  struct VirtualSignature {
    std::string object;
    std::vector<std::string> params;
    std::string result;

    std::string Args() const;
  };
  VirtualSignature GetVirtualSignature(const clang::CXXMethodDecl *method);
  std::string GetVirtualMethodName(const clang::CXXMethodDecl *method);
  // The name of the method that a call to method calls, through member unless
  // it is an operator.
  // The path of the function that a call of method through member calls.
  std::string GetCalledMethodPath(const clang::CXXMethodDecl *method,
                                  const clang::MemberExpr *member);
  std::string GetCalledMethodName(const clang::CXXMethodDecl *method,
                                  const clang::MemberExpr *member);
  virtual void EmitVPtrField(const clang::CXXRecordDecl *decl);
  static std::string GetVTableName(size_t index);
  void EmitVPtrWrites(const clang::CXXRecordDecl *decl);
  virtual std::string ConvertVPtrWrite(const BasePath &path,
                                       const std::string &value);
  virtual std::string ReadVPtr(const std::string &ptr);
  virtual std::string CopyPointer(const std::string &ptr);
  virtual std::string ConvertDeletedObject(const clang::CXXRecordDecl *decl);
  std::string ConvertThunk(const clang::CXXRecordDecl *decl,
                           const BasePath &path,
                           const clang::CXXMethodDecl *method);
  std::string ConvertCovariantResult(const std::string &call,
                                     clang::QualType from, clang::QualType to);
  std::string ConvertVTable(const clang::CXXRecordDecl *decl,
                            const BasePath &path);
  std::string ConvertDynamicCastOf(const std::string &ptr,
                                   const clang::CXXRecordDecl *record,
                                   clang::QualType type);
  std::string GetCastKey(const clang::CXXRecordDecl *source,
                         const clang::CXXRecordDecl *target);
  virtual std::string ConvertCastResult(const std::string &ptr);
  virtual const char *GetCastResultType() const;
  virtual std::string ConvertToVoidPointer(const std::string &ptr);
  virtual std::string ConvertDynamicCastResult(const std::string &result,
                                               clang::QualType type);
  virtual std::string ConvertToVPtrBase(const std::string &ptr,
                                        const clang::CXXRecordDecl *decl,
                                        const BasePath &path);
  std::string ConvertVirtualDeleteCall(const clang::CXXRecordDecl *decl,
                                       std::string_view entry = "__delete");
  bool ConvertVirtualDelete(clang::CXXDeleteExpr *expr);
  virtual std::string GetGenericPointer(const std::string &type) const;
  void EmitVirtualDestructors(const clang::CXXRecordDecl *decl);
  void EmitVTables(clang::CXXRecordDecl *decl);

  bool NeedsScopedDestructor(const clang::VarDecl *decl) const;

  bool NeedsStaticDestructor(const clang::VarDecl *decl) const;

  bool VarTypeNeedsDestructor(clang::QualType type) const;

  bool TemporaryNeedsDestructor(clang::QualType type) const;

  // An expression that destroys the static object of the name, for a variable
  // or, if decl is null, a temporary.
  virtual std::string StaticDestructorCall(std::string_view name,
                                           const clang::VarDecl *decl);

  void EmitScopedDestructor(const clang::VarDecl *decl);

  // An object that destroys the variable, or calls the function of its cleanup
  // attribute, at the end of its scope.
  std::string GetScopeGuard(const clang::VarDecl *decl);

  virtual std::string DestructorGuard(std::string_view name);

  void EmitDeallocation(clang::CXXDeleteExpr *expr,
                        const std::string &argument_as_string);

  virtual void SetUFCSReceiver(clang::Expr *base, bool is_arrow,
                               const clang::CXXMethodDecl *method);

  void ConvertUserOperatorCall(clang::CXXOperatorCallExpr *expr);

  // A call to the copy or the move operator= of a class, method.
  void ConvertAssignCall(clang::CallExpr *expr,
                         const clang::CXXMethodDecl *method);

  virtual std::string GetUFCSName(const clang::CXXMethodDecl *method) const;

  virtual bool ThisIsRustPtr() const;

  // Whether the default member initializer of an aggregate is converted, where
  // `this` is the object that the list initializes.
  bool in_default_init_ = false;

  void ConvertCXXConstructorBody(clang::CXXConstructorDecl *decl);
  // The object that decl constructs, before its body runs.
  void EmitConstructorInit(clang::CXXConstructorDecl *decl);

  void EmitConstructorFieldInits(clang::CXXConstructorDecl *decl);

  virtual std::string
  ConvertConstructorFieldWrite(const std::string &field_name,
                               const std::string &value);

  virtual const char *GetConstructorSelf() const;

  virtual std::string CreatePlacementStorage(clang::QualType type,
                                             std::string_view name = "__v");

  virtual std::string PlacementStorageType(clang::QualType type);

  virtual std::string PlacementStorageValue(clang::QualType type);

  // The receiver of a constructor that constructs the record in the storage of
  // the variable named name.
  virtual std::string GetPlacementReceiver(std::string_view name = "__v") const;

  // The receiver of a constructor that constructs field of the record that
  // the converted constructor constructs.
  virtual std::string GetFieldPlacementReceiver(std::string_view field) const;

  virtual std::string GetFieldReceiver(std::string_view receiver,
                                       std::string_view field) const;

  virtual std::string GetElementReceiver(std::string_view receiver,
                                         std::string_view index) const;

  // The receiver of the constructor that a delegating constructor calls.
  virtual const char *GetDelegatingReceiver() const;

  // Whether the variable can be constructed in place by its initializer.
  virtual bool CanConstructVarInPlace(const clang::VarDecl *decl) const;

  virtual std::string TakePlacementValue(clang::QualType type);

  virtual std::string GetReturnSlotReceiver(std::string_view slot) const;

  virtual std::string GetReturnSlotArg(std::string_view receiver) const;

  virtual void InitializeReturnSlot(clang::QualType type, clang::Expr *value);

  std::string GetReturnSlotParam(clang::QualType type);

  virtual bool VisitCXXConstructorDecl(clang::CXXConstructorDecl *decl);

  virtual bool VisitFieldDecl(clang::FieldDecl *decl);

  virtual bool VisitNamespaceDecl(clang::NamespaceDecl *decl);

  void ConvertTopLevelDecls(clang::DeclContext *decls);
  bool VisitLinkageSpecDecl(clang::LinkageSpecDecl *decl);

  void ConvertDeclContext(clang::DeclContext *decl);

  void ConvertNamespaceMember(clang::Decl *decl);

  virtual bool VisitTypedefDecl(clang::TypedefDecl *decl);
  virtual bool VisitTypeAliasDecl(clang::TypeAliasDecl *decl);
  virtual bool VisitTypeAliasTemplateDecl(clang::TypeAliasTemplateDecl *decl);

  bool VisitStaticAssertDecl(clang::StaticAssertDecl *decl);
  bool VisitConceptDecl(clang::ConceptDecl *decl);

  virtual bool VisitCompoundStmt(clang::CompoundStmt *stmt);

  virtual bool VisitDeclStmt(clang::DeclStmt *stmt);

  // Converts the classes that a statement that isn't converted declares, which
  // may be arguments of templates.
  void HoistLocalClasses(const clang::Stmt *stmt);

  virtual bool VisitReturnStmt(clang::ReturnStmt *stmt);

  virtual bool VisitGotoStmt(clang::GotoStmt *stmt);

  bool VisitGCCAsmStmt(clang::GCCAsmStmt *stmt);
  bool VisitFileScopeAsmDecl(clang::FileScopeAsmDecl *decl);
  void ConvertAssembly(clang::GCCAsmStmt *stmt);
  void ConvertAssemblyFunction(clang::FunctionDecl *decl,
                               const std::string &symbol);

  void ConvertCondition(clang::Expr *cond);

  void ConvertBoolOperand(clang::Expr *operand);

  // Converts cond, the condition of an if, which ends its borrows.
  void ConvertIfCondition(clang::Expr *cond);

  virtual bool VisitIfStmt(clang::IfStmt *stmt);

  bool VisitAttributedStmt(clang::AttributedStmt *stmt);

  virtual bool VisitWhileStmt(clang::WhileStmt *stmt);

  void ConvertConditionVariableTest(clang::DeclStmt *cond_var,
                                    clang::Expr *cond);

  virtual bool VisitDoStmt(clang::DoStmt *stmt);

  virtual bool VisitForStmt(clang::ForStmt *stmt);

  virtual bool VisitCXXForRangeStmt(clang::CXXForRangeStmt *stmt);

  bool VisitCXXTryStmt(clang::CXXTryStmt *stmt);

  bool VisitCXXThrowExpr(clang::CXXThrowExpr *expr);

  bool VisitCXXTypeidExpr(clang::CXXTypeidExpr *expr);

  // A return statement, of the function from the body of a try block.
  void ConvertReturn(llvm::function_ref<void()> value);

  // Those that an exception thrown for an object of the type converts to, the
  // elements of the array that libcc2rs::throw takes.
  std::string GetExceptionConversions(clang::QualType type);

  // The value of the pointer that __p points to, and a pointer to a copy of it
  // that is converted to type.
  virtual std::string ReadThrownPointer();

  // A pointer to a new null pointer of the type.
  virtual std::string AllocateThrownNull(clang::QualType type);

  virtual std::string ConvertThrownPointer(clang::QualType type,
                                           const std::string &value);

  virtual const char *GetTypeNameFunction() const { return "name_unsafe"; }

  virtual const char *GetThrowFunction() const { return "throw_unsafe"; }

  // Translates a try block, which is that of function if there is one.
  void ConvertTry(clang::CXXTryStmt *stmt, clang::FunctionDecl *function);

  bool EndsExceptions(const clang::FunctionDecl *decl);
  // Whether an exception may leave a destructor of a program that catches some.
  bool MayThrow(clang::CXXDestructorDecl *decl);

  void EmitUnwindGuard(const std::string &destroy);
  // Destroys the members at the end of the block, also if an exception is
  // thrown.
  void EmitMemberGuards(const clang::CXXRecordDecl *decl);

  void EmitDestroyGuard(std::string_view name, std::string_view guard,
                        const std::string &destroy);
  bool EmitElementsGuard(clang::QualType element_type, const std::string &first,
                         const std::string &element = "");
  virtual std::string DestroyElement(std::string_view first,
                                     std::string_view index) const;

  virtual std::string DestroyMember(const clang::FieldDecl *field);

  // Destroys the object that this points to.
  virtual std::string DestroyObject();

  std::string GetFunctionResultAsString(clang::QualType type);

  virtual bool VisitBreakStmt(clang::BreakStmt *stmt);

  virtual bool VisitContinueStmt(clang::ContinueStmt *stmt);

  struct TempMaterializationCtx {
    std::vector<std::optional<clang::QualType>> materialized_args;
    std::string temporary_bindings;

    TempMaterializationCtx(size_t num_args)
        : materialized_args(num_args), materialized_refs_(num_args) {}

    const std::string &GetOrMaterialize(
        unsigned argument_num,
        llvm::function_ref<std::pair<std::string, std::string>(clang::QualType)>
            materialize_fn);

    // str, preceded by the bindings of the temporaries that it refers to.
    std::string Wrap(std::string str) const;

  private:
    std::vector<std::string> materialized_refs_;
  };

  // args are the arguments of expr, including its receiver.
  std::string
  ConvertIRFragment(llvm::ArrayRef<TranslationRule::BodyFragment> fragments,
                    llvm::ArrayRef<clang::TemplateArgument> bindings,
                    clang::Expr *expr, llvm::ArrayRef<clang::Expr *> args,
                    TempMaterializationCtx *ctx);

  // Converts the statements of a rule. An assignment to an argument is
  // converted like one of the C++ code.
  std::string ConvertRuleStatements(
      const TranslationRule::ExprRule &rule,
      llvm::ArrayRef<TranslationRule::BodyFragment> statements,
      llvm::ArrayRef<clang::TemplateArgument> bindings, clang::Expr *expr,
      llvm::ArrayRef<clang::Expr *> args, TempMaterializationCtx *ctx);

  std::string
  ConvertGenericCall(const TranslationRule::GenericCallFragment &call,
                     llvm::ArrayRef<clang::TemplateArgument> bindings,
                     clang::Expr *expr, llvm::ArrayRef<clang::Expr *> args,
                     TempMaterializationCtx *ctx);

  std::string
  GetRequirementTrait(const TranslationRule::GenericCallFragment &call,
                      const clang::Expr *expr);

  void EmitRequirementImpls();
  void EmitRequirementImpl(const RuleRegistry::RequirementImpl &impl);

  std::string GetRequirementArgAsString(clang::QualType type);
  // The type of a parameter of the trait that is implemented.
  clang::QualType GetRequirementParamType(clang::QualType type);
  // Whether its references to const are written without it, as those of the
  // iterators of a const container.
  bool requirement_without_const_ = false;

  virtual std::string GetStoragePointerAsString(std::string object);

  std::vector<std::string>
  GetRequirementTraitArgs(const RuleRegistry::RequirementImpl &impl);

  std::string
  GetRequirementTraitPath(const RuleRegistry::RequirementImpl &impl);

  // Tells apart the impls for C++ types that are the same in Rust, if they
  // select different constructors.
  std::string GetOverloadTag(const RuleRegistry::RequirementImpl &impl);

  void EmitRequirementAliases(const RuleRegistry::RequirementImpl &impl);

  void EmitRequirementMethod(const clang::FunctionDecl *method,
                             const std::string &overload_tag);

  virtual const RecordTraitSpelling &
  GetRecordTraitSpelling(const RecordTrait &trait) const;

  virtual std::string GetStorageReceiver(std::string_view name) const;

  // The object expr, or *expr if is_arrow, as an operand of the assign macro.
  virtual std::string ConvertObjectOperand(clang::Expr *expr,
                                           bool is_arrow = false);

  void AddSpecialMemberDerives(const clang::RecordDecl *decl,
                               std::vector<const char *> &attrs);

  virtual std::string DerefPtrExpr(std::string_view ptr_expr,
                                   clang::QualType pointee_type);

  struct PlaceholderCtx {
    unsigned arg_idx;
    std::optional<clang::QualType> implicit_convert_to;
    TempMaterializationCtx *materialize_ctx;
    bool conditional;
    int materialize_idx; // <0 = no idx, >=0 idx valid
    TranslationRule::Access access;
    bool is_receiver;
    bool is_cpp_ptr;
    bool maps_to_rust_ptr;
    bool declared_in_rule_as_rust_ptr;
    bool is_index_base;
    bool by_ref = false;

    bool needs_materialization() const {
      return materialize_ctx && materialize_idx >= 0 &&
             declared_in_rule_as_rust_ptr && !is_cpp_ptr && !maps_to_rust_ptr;
    }

    bool needs_pointer_receiver() const {
      return is_receiver && !maps_to_rust_ptr && declared_in_rule_as_rust_ptr;
    }

    bool needs_object_receiver() const {
      return is_receiver && is_cpp_ptr && !declared_in_rule_as_rust_ptr;
    }

    bool needs_ptr_wrap() const {
      return !is_receiver && !is_cpp_ptr && !maps_to_rust_ptr &&
             declared_in_rule_as_rust_ptr;
    }

    bool needs_lvalue() const {
      return access == TranslationRule::Access::kBorrowMut;
    }

    void dump() const;
  };

  // Converts the calls that are converted to something other than a call,
  // and returns whether expr is one.
  void EmitConstant(const clang::APValue &value, clang::QualType type);

  bool ConvertBitQuery(clang::CallExpr *expr);

  bool ConvertElementwiseCall(clang::CallExpr *expr);

  bool ConvertSimdCall(clang::CallExpr *expr);

  bool ConvertSpecialCall(clang::CallExpr *expr);

  void ConvertUndestroyedObject(clang::Expr *object, bool is_arrow);

  bool CallReturnsReferenceMarker(const clang::CallExpr *expr) const;

  // Converts the call expr, and returns the temporaries of the arguments of a
  // call translated by a rule.
  virtual std::optional<TempMaterializationCtx>
  ConvertCallExpr(clang::CallExpr *expr);

  // Emits the result of the call expr, which was converted to str.
  virtual void EmitCallResult(clang::CallExpr *expr, std::string str,
                              const TempMaterializationCtx *temps);

  struct CallArg {
    enum class Kind : int8_t {
      Hoisted,
      Inline,
      Materialized,
    };

    std::string param_name;
    std::string ref_temp_name;
    clang::QualType param_type;
    clang::Expr *expr;
    Kind kind;
  };

  struct CallInfo {
    std::vector<CallArg> args;
    std::vector<clang::Expr *> variadic_args;
    clang::CallExpr *expr;
    bool is_variadic;
    bool is_fn_ptr_call;
    bool is_libc_passthrough;
    // The variadic arguments are in a list, as for the functions of the
    // program.
    bool has_list_of_variadic_args;
    // The variadic arguments are passed as a list to the function of the
    // runtime with the name and a v, as one has the type long double, which
    // Rust doesn't have.
    bool passes_long_double = false;
  };

  CallInfo CollectCallInfo(clang::CallExpr *expr);

  void ConvertParamTy(clang::QualType param_type, clang::Expr *expr);

  virtual void ConvertParamTyConstCast(clang::QualType param_type,
                                       clang::Expr *expr);

  // Casts str, an operand of type from, to the scalar type to, unless it has
  // that type in Rust already.
  // The type of the functions of the pointers of a type of pointers to members.
  std::string
  GetMemberFunctionTypeAsString(const clang::MemberPointerType *type);

  // Whether the function type that is converted next is the one of a member
  // function, whose first parameter is the object.
  bool is_member_function_type_ = false;

  std::string ConvertScalarCast(std::string str, clang::QualType from,
                                clang::QualType to);

  virtual std::string ConvertPointeeCast(std::string str,
                                         const clang::Expr *from,
                                         clang::QualType to);

  void ConvertFunctionPointerTransmute(clang::Expr *expr, clang::QualType type);

  // Evaluates the object of the call of a member before the arguments that are
  // evaluated before the call.
  void HoistReceiver(const CallInfo &info);

  // The callee is evaluated where C++ does, if it isn't null.
  void EmitHoistedArgs(CallInfo &info, clang::Expr *callee = nullptr);

  // Whether a call through a pointer must evaluate the pointer, in a variable,
  // before arguments that are evaluated before the call.
  bool EvaluatesCalleeFirst(CallInfo &info);

  void EmitArgList(const CallInfo &info);

  // Converts an argument of call by convert. The borrows that it keeps last
  // until the end of the statement, and so during the evaluation of the next
  // arguments and the call. If they may write what is borrowed, a block ends
  // them.
  std::string ConvertArg(const clang::Expr *call,
                         llvm::function_ref<void()> convert);

  // The variadic arguments, each followed by a comma, converted to VaArg if
  // into_va_arg.
  void EmitVariadicArgs(llvm::ArrayRef<clang::Expr *> args, bool into_va_arg);

  void EmitCall(CallInfo &&info);

  void ConvertGenericCallExpr(clang::CallExpr *expr);

  bool ConvertCallOfOwnArgument(clang::CallExpr *expr);

  clang::Expr *BindObject(clang::Expr *object);
  static bool HoistsArgs(const CallInfo &info);

  virtual void EmitFnPtrCall(clang::CallExpr *expr);

  // What comes between the value of a pointer and the arguments of its call.
  virtual const char *GetFnPtrCallSuffix(const clang::Expr *callee) const;

  virtual std::string ConvertCalledLambda(clang::Expr *callee);

  void ConvertLambdaCall(clang::CallExpr *expr,
                         const clang::CXXRecordDecl *lambda);

  virtual void
  ConvertLambdaToFunctionPointer(clang::Expr *lambda,
                                 const clang::CXXConversionDecl *conversion);

  void EmitLambdaFunctionPointer(const clang::CXXRecordDecl *lambda,
                                 clang::CXXMethodDecl *call_operator);

  virtual void
  ConvertFunctionToFunctionPointer(const clang::FunctionDecl *fn_decl);

  virtual void EmitFunctionPointer(const std::string &name,
                                   const clang::FunctionProtoType *proto);

  std::string GetFunctionRefName(const clang::FunctionDecl *fn_decl);

  virtual bool TypeIsCopyable(clang::QualType ty) const {
    if (IsFunctionPointer(ty) || ty->isFunctionType() || ty->isBuiltinType() ||
        ty->isEnumeralType() || ty->isMemberDataPointerType()) {
      return true;
    }
    if (ty->getAsRecordDecl()) {
      return RecordDerivesCopy(ty);
    }
    return false;
  }

  virtual void ConvertVAArgCall(clang::CallExpr *expr);

  virtual void ConvertVariadicArg(clang::Expr *arg);

  bool VisitCallExpr(clang::CallExpr *expr);

  virtual bool VisitIntegerLiteral(clang::IntegerLiteral *expr);

  virtual bool VisitFloatingLiteral(clang::FloatingLiteral *expr);

  bool VisitImaginaryLiteral(clang::ImaginaryLiteral *expr);

  virtual bool VisitCharacterLiteral(clang::CharacterLiteral *expr);

  std::string GetCodeUnitArrayLiteral(const clang::StringLiteral *expr);

  std::string GetCharArrayLiteral(const clang::StringLiteral *expr);

  bool IsArrayInitContext() const;

  // Rust doesn't accept an access through a null pointer that it sees.
  void HideNullPointer(clang::Expr *pointer);

  // The operand that Rust must not know the value of.
  const clang::Expr *opaque_ = nullptr;

  // Evaluates the sizes in the type of a parameter that have side effects.
  void ConvertSizeEffects(clang::QualType type);

  std::optional<std::string> GetNarrowedConstant(const clang::Expr *expr,
                                                 clang::QualType to);

  std::string GetEscapedStringLiteral(clang::Expr *expr, uint64_t pad_nulls = 0,
                                      size_t max_size = SIZE_MAX) const;
  virtual bool VisitStringLiteral(clang::StringLiteral *expr);

  bool VisitSourceLocExpr(clang::SourceLocExpr *expr);

  void EnterDefaultExpr(const clang::Expr *expr);
  clang::Expr *GetSourceLocationLiteral(const clang::APValue &value,
                                        clang::QualType type,
                                        clang::SourceLocation loc,
                                        bool is_file);

  virtual bool VisitCXXBoolLiteralExpr(clang::CXXBoolLiteralExpr *expr);

  void EmitBoolLiteral(bool value);

  // The value of expr, an integer constant expression.
  void EmitEvaluatedInt(clang::Expr *expr);

  virtual void EmitNullPointer();

  void EmitTypedNullPointer(clang::QualType type);

  bool VisitCXXNoexceptExpr(clang::CXXNoexceptExpr *expr);

  void ConvertIntegerToEnumeralCast(clang::Expr *to, clang::Expr *from);

  void ConvertIntegralToBooleanCast(clang::ImplicitCastExpr *expr);

  virtual bool VisitImplicitCastExpr(clang::ImplicitCastExpr *expr);

  virtual bool VisitExplicitCastExpr(clang::ExplicitCastExpr *expr);

  // Converts expr, a pointer or a reference, and casts it with suffix, that of
  // GetConstCastSuffix, if any.
  void ConvertConstCast(clang::Expr *expr, const char *suffix);

  // A pointer to the operand of a cast to a reference to another type, cast to
  // a pointer to that type.
  virtual std::string
  ConvertReinterpretedPointer(clang::ExplicitCastExpr *expr);

  virtual bool VisitBinaryOperator(clang::BinaryOperator *expr);
  bool VisitCXXRewrittenBinaryOperator(clang::CXXRewrittenBinaryOperator *expr);

  void ConvertAssignmentRef(clang::BinaryOperator *expr);

  // How the translation of an assignment evaluates its operands, so that, as
  // in C++, the right one is evaluated before the left one, and the left one
  // designates the same object each time it is evaluated.
  enum class AssignmentOrder {
    // As the translation of the operator does.
    Usual,
    // The right operand is evaluated first, into a variable, as the left one
    // is read before it otherwise, when translated to `lhs = lhs op rhs`.
    RhsFirst,
    // The right operand, and then the left one, once, to a reference or
    // pointer to the object.
    Once,
  };
  AssignmentOrder GetAssignmentOrder(clang::BinaryOperator *expr);
  void ConvertAssignmentRhsFirst(clang::CompoundAssignOperator *expr);
  virtual void ConvertAssignmentOnce(clang::BinaryOperator *expr);

  // Whether the arguments a and b of a call, or an argument and the receiver,
  // may conflict if they are evaluated in the call instead of before it: as
  // Rust borrows the variables that one of them names while the other one is
  // evaluated.
  virtual bool ArgsMayConflict(const clang::Expr *a, const clang::Expr *b) {
    return ReferToCommonVar(a, b) || (ReferencesThis(a) && ReferencesThis(b));
  }

  // Whether reading an object borrows it, or the array that it is in.
  virtual bool BorrowsPlaces() const { return false; }
  // Whether init copies an object that it borrows: one that may be in the same
  // array as the storage that the copy is written to.
  bool CopiesBorrowedObject(const clang::Expr *init) const;

  // Whether a Rust reference to the object that expr designates can be made.
  virtual bool CanBorrowPlace(const clang::Expr *expr) const { return true; }
  // Whether pointers to var may be made.
  virtual bool IsForeignType(clang::QualType type) const;

  virtual bool IsForeignFunction(const clang::FunctionDecl *function) const;

  virtual bool IsForeignResult(clang::QualType type) const;

  virtual bool IsForeignParam(const clang::FunctionDecl *function,
                              unsigned index) const;

  // Whether decl is an enum of a system header that has no rule.
  bool IsForeignEnum(const clang::EnumDecl *decl) const;

  // What the function gets a copy of for a pointer parameter, in brackets, if
  // it isn't the rest of the array.
  virtual std::string GetForeignExtent(const clang::FunctionDecl *,
                                       unsigned) const {
    return "";
  }

  std::string GetForeignEnumerator(const clang::EnumConstantDecl *decl,
                                   clang::QualType type);

  virtual void ConvertForeignRecord(clang::RecordDecl *record);
  virtual bool MayBePointedTo(const clang::VarDecl *var);
  // Whether reading var to find an object keeps var borrowed while the object
  // is written.
  virtual bool IsBorrowedWhileWriting(const clang::VarDecl *var) const {
    return false;
  }
  // Whether evaluating expr may write to the object that lhs designates, or
  // to a value that evaluating lhs reads.
  bool MayChangePlace(const clang::Expr *expr, const clang::Expr *lhs);

  // Whether the value assigned to an object has to be evaluated before the
  // object, as either may have effects on the other.
  bool EvaluatesValueFirst(const clang::Expr *lhs, const clang::Expr *rhs);
  // Whether the values that lhs reads that may stay borrowed while the object
  // it designates is written may be the object.
  bool MayBorrowWrittenObject(const clang::Expr *lhs);

  // Emits `lhs = value`, where value is the result of a compound assignment
  // to lhs, and then the value of lhs, if used. rhs is the right operand of
  // the compound assignment, or null if it has already been evaluated.
  // Assigns the value rhs to lhs, which is evaluated after it.
  virtual void EmitSetOrAssign(clang::Expr *lhs, std::string_view rhs);

  virtual void EmitCompoundSetOrAssign(clang::Expr *lhs, clang::Expr *rhs,
                                       std::string_view value);

  virtual void ConvertBinaryOperator(clang::BinaryOperator *expr);

  // Whether the compound assignment expr computes its result in another type
  // than that of its left operand, and so is translated to
  // `lhs = (lhs op rhs) as T`.
  virtual bool IsComputedInOtherType(clang::CompoundAssignOperator *expr) {
    return GetUnsafeTypeAsString(expr->getLHS()->getType()) !=
           GetUnsafeTypeAsString(expr->getComputationResultType());
  }

  // The value that the compound assignment expr assigns to its left operand.
  // Optional operand strings refer to values that have already been evaluated;
  // that of the right one is required for pointers.
  std::string ConvertCompoundAssignValue(clang::CompoundAssignOperator *expr,
                                         std::string_view lhs_value = {},
                                         std::string_view rhs_value = {});

  // Finds the object lhs once, after it evaluates value, which is bound to
  // right. The body, of the object, updates it and has the value of the block.
  void
  EmitUpdateOnce(clang::Expr *lhs, std::string_view value,
                 std::string_view right,
                 llvm::function_ref<std::string(const std::string &)> get_body);

  // The bit-fields of a struct with the layout of C++ are packed in arrays of
  // bytes.
  bool IsPackedBitField(const clang::FieldDecl *field) const;

  std::vector<BitStorage>
  GetPackedBitStorages(const clang::RecordDecl *decl) const {
    return EmitsReprCForRecords() ? GetBitStorages(decl)
                                  : std::vector<BitStorage>{};
  }

  // The bit-field that expr designates, if packed.
  const clang::FieldDecl *GetPackedBitField(const clang::Expr *expr) const {
    auto *field = expr->getSourceBitField();
    return field && IsPackedBitField(field) ? field : nullptr;
  }

  BitStorage GetBitStorage(const clang::FieldDecl *field) const;

  // The type and first arguments of a method of BitStorage for a bit-field.
  std::string GetBitsArgs(const clang::FieldDecl *field);

  // Whether expr is a field, or in one, that only raw pointers can point to.
  bool IsUnalignedField(const clang::Expr *expr) const;
  std::string ConvertUnalignedPointer(clang::Expr *expr, bool is_const);

  // Reads, or writes, what is updated once: a bit-field of an object, or of
  // storage if packed, a field that may not be aligned, or any other object.
  std::string ReadUpdated(const clang::Expr *expr, const std::string &object);
  std::string WriteUpdated(const clang::Expr *expr, const std::string &object,
                           const std::string &value);

  // The values of the fields of record in a struct expression.
  void ConvertFieldValues(
      const clang::RecordDecl *record,
      llvm::function_ref<clang::Expr *(const clang::FieldDecl *)> get_init);

  // Initializes the bit-field of the object that the receiver points to.
  virtual std::string WriteBitFieldOf(const std::string &receiver,
                                      const clang::FieldDecl *field,
                                      const std::string &value);

  // The pointer to the object that a member is of.
  virtual std::string ConvertRecordPtr(clang::MemberExpr *) {
    llvm_unreachable("fields are borrowed in the unsafe model");
  }

  const clang::FieldDecl *GetTruncatedBitField(const clang::Expr *expr) const {
    auto *field = expr->getSourceBitField();
    return field && IsTruncatedBitField(ctx_, field) ? field : nullptr;
  }

  // The value that is stored in the bit-field, which is value, except that it
  // has only the bits of the field. Any value that is not of one is returned.
  std::string TruncateToBitField(const clang::Expr *lhs,
                                 std::string value) const;
  std::string TruncateToBitField(const clang::FieldDecl *field,
                                 std::string value) const;

  bool ConvertBitFieldIncAndDec(clang::UnaryOperator *expr);

  // Whether the next packed bit-field is converted to its storage.
  bool converts_bit_storage_ = false;

  virtual bool ConvertIncAndDec(clang::UnaryOperator *expr);

  virtual bool VisitUnaryOperator(clang::UnaryOperator *expr);

  virtual bool VisitStmtExpr(clang::StmtExpr *expr);

  virtual bool ConvertLValueConditional(clang::ConditionalOperator *expr);

  virtual bool
  VisitBinaryConditionalOperator(clang::BinaryConditionalOperator *expr);

  virtual bool VisitConditionalOperator(clang::ConditionalOperator *expr);

  // A branch of a conditional operator of the given type.
  virtual void ConvertConditionalBranch(clang::Expr *expr,
                                        clang::QualType type);

  bool VisitPackIndexingExpr(clang::PackIndexingExpr *expr);

  virtual bool VisitDeclRefExpr(clang::DeclRefExpr *expr);

  virtual void ConvertDeclRefValue(clang::Expr *expr, clang::ValueDecl *decl);

  std::string ConvertDeclRef(clang::Expr *expr, clang::ValueDecl *decl);

  virtual bool VisitParenExpr(clang::ParenExpr *expr);

  void ConvertMemberExpr(clang::MemberExpr *expr);

  static const clang::Expr *GetFieldReadCall(const clang::MemberExpr *expr);

  virtual bool VisitMemberExpr(clang::MemberExpr *expr);

  virtual bool VisitCXXThisExpr(clang::CXXThisExpr *expr);

  virtual bool VisitInitListExpr(clang::InitListExpr *expr);

  bool VisitCXXParenListInitExpr(clang::CXXParenListInitExpr *expr);

  virtual void ConvertScalarInitList(clang::InitListExpr *expr);
  // is_empty: whether the list, as written, has no initializers.
  virtual void ConvertRecordInitList(clang::InitListExpr *expr, bool is_empty);
  void ConvertLibraryRecordInitList(clang::InitListExpr *expr);

  virtual void ConvertLibraryFieldInit(clang::QualType type,
                                       clang::Expr *init) {
    ConvertVarInit(type, init);
  }

  // Builds the union whose active member is field.
  virtual void ConvertUnionValue(clang::QualType type,
                                 const clang::FieldDecl *field,
                                 clang::Expr *init);
  virtual std::string GetZeroUnionAsString(clang::QualType type);
  void AddUnionDefaultTrait(const clang::RecordDecl *decl);
  void ConvertUnionMethods(clang::RecordDecl *decl);
  // The pointer to the object in a union at a place of type ManuallyDrop.
  std::string GetFieldAs(const clang::FieldDecl *field, std::string_view place);
  virtual std::string GetUnionMemberReceiver(const clang::FieldDecl *field,
                                             std::string_view receiver);
  void
  EmitUnionInit(clang::QualType type, const clang::FieldDecl *field,
                clang::Expr *init, const std::string &receiver,
                llvm::function_ref<std::string(const std::string &)> write);
  void EmitUnionConstructorInit(const clang::CXXConstructorDecl *decl);
  virtual void ConvertArrayInitList(clang::InitListExpr *expr);
  bool IsBroadcastArrayInitList(clang::InitListExpr *expr);
  bool HasManyImplicitElements(clang::InitListExpr *expr);
  std::string GetElementOfList(clang::InitListExpr *expr);

  // Objects of this many bytes aren't made on the stack.
  static constexpr int64_t kLargeObject = 1 << 20;
  bool VisitOpaqueValueExpr(clang::OpaqueValueExpr *expr);

  bool VisitCoawaitExpr(clang::CoawaitExpr *expr);

  bool VisitCoyieldExpr(clang::CoyieldExpr *expr);

  bool VisitCoreturnStmt(clang::CoreturnStmt *stmt);
  bool VisitArrayInitIndexExpr(clang::ArrayInitIndexExpr *expr);
  virtual bool VisitArrayInitLoopExpr(clang::ArrayInitLoopExpr *expr);

  virtual bool VisitCompoundLiteralExpr(clang::CompoundLiteralExpr *expr);

  virtual bool VisitArraySubscriptExpr(clang::ArraySubscriptExpr *expr);

  virtual bool VisitCXXNullPtrLiteralExpr(clang::CXXNullPtrLiteralExpr *expr);

  virtual bool VisitGNUNullExpr(clang::GNUNullExpr *expr);

  virtual bool VisitCXXNewExpr(clang::CXXNewExpr *expr);

  bool ConvertNewInStorage(clang::CXXNewExpr *expr);

  virtual std::string CreateNewStorage(clang::CXXNewExpr *expr);

  // Allocates __n objects that are zero.
  virtual std::string AllocateElements(clang::QualType type);

  // A call of a library function that calls one that the program replaces.
  bool ConvertReplacedAllocation(clang::CallExpr *expr);

  // The new and delete expressions that UsesOwnAllocation is true for.
  bool ConvertOwnNew(clang::CXXNewExpr *expr);

  bool ConvertNewOfArrays(clang::CXXNewExpr *expr);
  bool ConvertNewOfList(clang::CXXNewExpr *expr);

  void InitializeElements(clang::Expr *init, clang::QualType element,
                          int64_t elements_per_object,
                          clang::QualType rows = clang::QualType());
  virtual std::string GetElementOfRows(std::string_view rows,
                                       clang::QualType row,
                                       std::string_view index);
  bool ConvertOwnDelete(clang::CXXDeleteExpr *expr);
  std::string ConvertOwnDeletion(clang::QualType type,
                                 clang::FunctionDecl *function);

  // The values of the parameters of an allocation function that a new or delete
  // expression provides, except those of the placement.
  struct AllocationArgs {
    // The size for operator new, and the memory for operator delete, which also
    // gets a size. A destroying operator delete gets the object.
    std::string first;
    std::string size;
    std::string alignment;
    std::string object;
  };
  std::string ConvertAllocationCall(clang::FunctionDecl *function,
                                    const AllocationArgs &args,
                                    llvm::ArrayRef<clang::Expr *> placement);
  // Pointers to void that are moved by bytes, and to and from other pointers.
  virtual std::string OffsetMemory(std::string_view memory,
                                   int64_t bytes) const;
  virtual std::string CastMemory(std::string_view memory, clang::QualType type);
  virtual std::string ConvertToMemory(std::string_view pointer) const;

  virtual bool VisitCXXDeleteExpr(clang::CXXDeleteExpr *expr);

  virtual bool VisitCXXConstructExpr(clang::CXXConstructExpr *expr);

  std::string ConvertUnusedArguments(clang::CXXConstructExpr *expr);
  void ConvertCXXConstructExprArgs(clang::CXXConstructExpr *expr);

  void ConvertArrayConstruct(clang::CXXConstructExpr *expr);

  virtual void ConvertArrayCXXConstructExpr(clang::CXXConstructExpr *expr);

  clang::CXXConstructExpr *GetElementConstruct(clang::CXXConstructExpr *expr);

  virtual bool
  VisitUnaryExprOrTypeTraitExpr(clang::UnaryExprOrTypeTraitExpr *expr);

  virtual bool VisitTypeTraitExpr(clang::TypeTraitExpr *expr);

  virtual bool VisitSizeOfPackExpr(clang::SizeOfPackExpr *expr);

  // Emits the value of `type` that has the bytes of `value`.
  void EmitBitCast(clang::Expr *value, clang::QualType type);
  virtual std::string ConvertBitCast(const std::string &value,
                                     clang::QualType from, clang::QualType to);
  virtual bool VisitArrayTypeTraitExpr(clang::ArrayTypeTraitExpr *expr);
  virtual bool VisitExpressionTraitExpr(clang::ExpressionTraitExpr *expr);

  virtual bool
  VisitConceptSpecializationExpr(clang::ConceptSpecializationExpr *expr);
  virtual bool VisitRequiresExpr(clang::RequiresExpr *expr);

  virtual bool VisitOffsetOfExpr(clang::OffsetOfExpr *expr);

  virtual bool VisitEnumDecl(clang::EnumDecl *decl);

  virtual std::string EnumeratorName(const clang::EnumConstantDecl *decl) const;

  virtual bool VisitCXXDefaultArgExpr(clang::CXXDefaultArgExpr *expr);
  virtual bool VisitConstantExpr(clang::ConstantExpr *expr);

  virtual bool VisitLambdaExpr(clang::LambdaExpr *expr);

  // With all the instances of the operator of a generic lambda, unless one is
  // given.
  virtual void
  ConvertCapturelessLambda(const clang::CXXRecordDecl *decl,
                           clang::CXXMethodDecl *call_operator = nullptr);

  virtual void ConvertLambdaCapture(const clang::FieldDecl *field,
                                    clang::Expr *init);

  void ConvertLambdaClosure(const clang::CXXRecordDecl *decl,
                            clang::CXXMethodDecl *call_operator);

  virtual bool VisitImplicitValueInitExpr(clang::ImplicitValueInitExpr *expr);
  virtual bool VisitCXXScalarValueInitExpr(clang::CXXScalarValueInitExpr *expr);

  virtual bool VisitSwitchStmt(clang::SwitchStmt *stmt);

  void EmitSwitchArm(const SwitchArm &arm, bool is_default);

  // Whether __v is the value of the case.
  void ConvertCaseTest(clang::CaseStmt *stmt);
  bool ConvertSwitchCaseCondition(clang::SwitchCase *stmt);

  virtual bool VisitVAArgExpr(clang::VAArgExpr *expr);

  virtual bool VisitCXXDefaultInitExpr(clang::CXXDefaultInitExpr *expr);

  virtual bool VisitAtomicExpr(clang::AtomicExpr *expr);

  bool ConvertAtomicBuiltin(clang::CallExpr *expr);
  // The thread may end in the call of the unsafe model, unwinding the stack.
  std::string AddCancellationPoint(clang::CallExpr *expr, std::string call);

  // Converts a call of a builtin that has no rule, as its operands can have any
  // type, or aren't evaluated.
  bool ConvertCompilerBuiltin(clang::CallExpr *expr);
  std::string GetAtomicFunction(std::string_view name) const;
  // The function that accesses an object of the type, _Atomic or volatile.
  std::string GetAccessFunction(std::string_view name,
                                clang::QualType type) const;
  bool IsVolatileObject(const clang::Expr *expr) const;
  // Whether a signal handler may access the object too. It isn't called during
  // such accesses in the refcount model.
  bool MayBeAccessedByHandler(const clang::Expr *expr);
  bool IsConstantValue(const clang::Expr *expr) const;
  // Whether the object is accessed with functions, through its address.
  bool IsSpecialAccess(const clang::Expr *expr) const;
  std::string ConvertAtomicPointer(clang::Expr *expr, bool is_object = false);
  std::string ConvertAtomicOperand(clang::Expr *expr,
                                   clang::QualType type = {});

  // Convert the operators on the lvalues of _Atomic and volatile types.
  void ConvertAtomicAssignment(clang::BinaryOperator *expr);
  bool ConvertAtomicIncAndDec(clang::UnaryOperator *expr);

  // The value of __v, the object, after op with __a, the operand. The offset of
  // a pointer is in objects if it is scaled.
  std::string GetAtomicUpdate(llvm::StringRef op, clang::QualType type,
                              bool scaled);
  void EmitAtomicUpdate(std::string_view ptr, clang::QualType type,
                        std::string_view operand, std::string_view value,
                        bool returns_new, std::string_view function = {});
  void EmitAtomicCompareExchange(std::string_view ptr,
                                 std::string_view expected,
                                 std::string_view desired,
                                 clang::QualType type);

  virtual bool VisitPredefinedExpr(clang::PredefinedExpr *expr);

  virtual bool VisitClassTemplateDecl(clang::ClassTemplateDecl *decl);

  // The specializations are converted with their template. That of an explicit
  // one, like a specialization of std::pointer_traits by the program, may not
  // be converted.
  bool TraverseClassTemplateSpecializationDecl(
      clang::ClassTemplateSpecializationDecl *decl);

  // The enumerators are referred to by the enumeration.
  bool TraverseUsingEnumDecl(clang::UsingEnumDecl *) { return true; }

  bool TraverseExplicitInstantiationDecl(clang::ExplicitInstantiationDecl *) {
    return true;
  }

  // Record the source code being converted, for the diagnostics.
  bool TraverseStmt(clang::Stmt *stmt);
  bool TraverseDecl(clang::Decl *decl);
  bool IsUnusedLibraryDecl(const clang::Decl *decl);

  // Prints the source code being converted, if any.
  void PrintLocation(llvm::raw_ostream &os) const;

  virtual bool
  VisitCXXStdInitializerListExpr(clang::CXXStdInitializerListExpr *expr);

protected:
#define StrCat(...) _StrCat(__FUNCTION__, __LINE__, __VA_ARGS__)

  // Appends the values, each followed by a space unless the code already ends
  // with whitespace, e.g., if the value is empty or is code from a Buffer.
  template <typename... Ts>
  inline void _StrCat(const char *func, int line, const Ts &...vals) {
    log() << '[' << func << ':' << line << "] ";
    ((log() << vals << '\n', *rs_code_ += vals,
      (rs_code_->empty() || rs_code_->ends_with(' ') ||
               rs_code_->ends_with('\n')
           ? void()
           : void(*rs_code_ += ' '))),
     ...);
  }

  class Buffer {
    std::string partial_code;
    std::string *full_code;
    Converter &c;

  public:
    Buffer(Converter &c) : full_code(c.rs_code_), c(c) {
      c.rs_code_ = &partial_code;
    }
    ~Buffer() { c.rs_code_ = full_code; }
    std::string str() && { return std::move(partial_code); }
  };

  template <auto kOpen, auto kClose> class PushDelim {
    Converter &c;
    bool enabled;

  public:
    PushDelim(Converter &c, bool enabled = true) : c(c), enabled(enabled) {
      if (enabled) {
        c.StrCat(kOpen);
      }
    }
    ~PushDelim() {
      if (enabled) {
        c.StrCat(kClose);
      }
    }
    PushDelim(const PushDelim &) = delete;
    PushDelim(PushDelim &&) = delete;
    PushDelim &operator=(const PushDelim &) = delete;
    PushDelim &operator=(PushDelim &&) = delete;
  };

  using PushBrace =
      PushDelim<token::kOpenCurlyBracket, token::kCloseCurlyBracket>;
  using PushParen = PushDelim<token::kOpenParen, token::kCloseParen>;
  using PushBracket = PushDelim<token::kOpenBracket, token::kCloseBracket>;

  template <typename T>
  inline std::string
  ToString(T node, std::optional<clang::QualType> implicit_convert_to = {}) {
    Buffer buf(*this);
    if constexpr (std::is_convertible_v<T, clang::Expr *>) {
      Convert(node, implicit_convert_to);
    } else {
      Convert(node);
    }
    return std::move(buf).str();
  }

  template <typename T> inline std::string ToStringBase(T node) {
    Buffer buf(*this);
    Converter::Convert(node);
    return std::move(buf).str();
  }

  virtual bool Convert(clang::QualType qual_type);

  virtual std::string ConvertPointeeType(clang::QualType ptr_type);

  virtual bool Convert(clang::Decl *decl);
  bool IsDiscardedObject(const clang::Stmt *stmt) const;
  virtual bool Convert(clang::Stmt *stmt);
  virtual bool Convert(clang::Expr *expr,
                       std::optional<clang::QualType> implicit_convert_to = {});

  virtual std::string GetDefaultAsString(clang::QualType qual_type);

  virtual std::string GetArrayDefaultAsString(clang::QualType qual_type);

  virtual std::string GetDefaultAsStringFallback(clang::QualType qual_type);

  virtual std::string ConvertVarDefaultInit(const clang::VarDecl *decl);

  virtual std::string ConvertVarZeroInit(const clang::VarDecl *decl);

  virtual std::string
  GetOverloadedFunctionName(const clang::CXXMethodDecl *decl);

  virtual std::string GetRecordName(const clang::NamedDecl *decl) const;

  std::string GetRecordSpelling(const clang::NamedDecl *decl) const;

  virtual std::vector<const char *>
  GetStructAttributes(const clang::RecordDecl *decl);

  virtual std::string GetUnsafeTypeAsString(clang::QualType qual_type) const;

  virtual bool NeedsMut(const clang::VarDecl *decl, clang::QualType type,
                        llvm::StringRef name) const;

  virtual void ConvertVarInit(clang::QualType qual_type, clang::Expr *expr);

  // The initial value of a field of a struct: `init`, or the default value
  // if null.
  virtual void ConvertFieldInit(const clang::FieldDecl *field,
                                clang::Expr *init);

  virtual void ConvertUnsignedArithOperand(clang::Expr *expr,
                                           clang::QualType type);

  virtual void ConvertEqualsNullPtr(clang::Expr *expr);
  void ConvertNullPtrEquality(clang::Expr *expr);

  virtual void ConvertPointerSubscript(clang::ArraySubscriptExpr *expr);

  virtual void ConvertPointerOffset(clang::Expr *base, clang::Expr *idx,
                                    bool is_addition = true);

  virtual void ConvertArraySubscript(clang::Expr *base, clang::Expr *idx,
                                     clang::QualType type);

  void EmitFlexibleArrayElementPtr(clang::Expr *array, clang::Expr *idx,
                                   bool is_mut);

  void ConvertReturnedVariable(clang::VarDecl *decl);

  void ConvertClearPadding(clang::Expr *pointer);

  bool OutlivesCopy(clang::Expr *source);

  void ConvertObjectAssignment(clang::Expr *lhs, clang::Expr *rhs);

  virtual void ConvertAssignment(clang::Expr *lhs, clang::Expr *rhs,
                                 std::string_view assign_operator);

  virtual void ConvertFunctionParameters(clang::FunctionDecl *decl);

  void ConvertParamList(llvm::ArrayRef<clang::ParmVarDecl *> params,
                        bool is_variadic);

  virtual void ConvertFunctionReturnType(clang::FunctionDecl *decl);

  virtual void ConvertFunctionMain(const clang::FunctionDecl *decl);

  virtual void ConvertAbstractClass(clang::CXXRecordDecl *decl);

  void ConvertCopyOrMoveTraitImpls(const clang::CXXRecordDecl *decl,
                                   bool (*predicate)(clang::CXXMethodDecl *));

  void ConvertCopyOrMoveTraitImpl(clang::CXXMethodDecl *method,
                                  const RecordTrait &trait);

  void ConvertCXXMethodDecls(const clang::CXXRecordDecl *decl,
                             const std::string_view signature,
                             bool (*predicate)(clang::CXXMethodDecl *));

  void ConvertVirtualMethods(clang::CXXRecordDecl *decl);

  bool ConvertOutOfLineVirtualMethod(clang::CXXMethodDecl *decl);

  virtual bool RecordImplementsClone(const clang::RecordDecl *decl);

  // The copy and move members that derive(Memberwise) writes.
  std::vector<const char *> GetMemberwiseMethods(const clang::RecordDecl *decl);

  bool RecordDerivesTriviallyCopyable(const clang::RecordDecl *decl);

  virtual void AddDefaultTrait(const clang::RecordDecl *decl);

  std::vector<const char *> GetTrueTypeTraits(const clang::RecordDecl *decl);

  virtual void ConvertDefaultValue(const clang::CXXRecordDecl *decl,
                                   const clang::CXXConstructorDecl *ctor);

  // The CopyAssignable and MoveAssignable impls that call a copy assignment
  // operator that isn't their method (GetWrappedCopyAssignment).
  void AddAssignmentTraits(const clang::CXXRecordDecl *decl);

  void EmitIteratorTraits(const clang::CXXRecordDecl *decl);

  virtual std::string
  GetAssignmentTraitSignature(const RecordTrait &trait) const;

  std::string GetCopyOrMoveSourceType(const RecordTrait &trait,
                                      std::string_view self = "Self") const;

  virtual void EmitByteSizeAttr(const clang::RecordDecl *decl);

  virtual void
  ConvertUnsignedArithBinaryOperator(clang::BinaryOperator *binary_operator,
                                     clang::Expr *expr,
                                     std::string_view value = {});

  virtual void ConvertAddrOf(clang::Expr *expr, clang::QualType pointer_type);

  void ConvertMemberPtr(clang::UnaryOperator *expr);

  void ConvertMemberFunctionPtr(const clang::CXXMethodDecl *method,
                                const clang::MemberPointerType *type);

  void ConvertMemberPtrCast(clang::CastExpr *expr);

  // The offset of the base at path, which is negative to convert from the
  // derived class.
  std::string GetOffsetInDerived(llvm::ArrayRef<clang::FieldDecl *> path,
                                 bool to_derived);

  virtual std::string
  ConvertMemberFunctionPtrCast(clang::CastExpr *expr,
                               llvm::ArrayRef<clang::FieldDecl *> path,
                               bool to_derived);

  std::string GetMemberPtrAsString(const clang::ValueDecl *member);

  virtual std::string GetFieldOffsetAsString(const clang::FieldDecl *field);

  void ConvertMemberPtrAccess(clang::BinaryOperator *expr);

  virtual std::string ConvertMemberPtrObject(clang::BinaryOperator *expr);

  virtual std::string GetMemberOfObjectAsString(std::string object,
                                                std::string member,
                                                clang::QualType type);

  virtual void ConvertDeref(clang::Expr *expr);

  void EmitDeref(std::string inner, clang::QualType pointee_type);

  virtual void EmitPointee(std::string ptr, clang::QualType pointee_type,
                           bool fresh);

  virtual void ConvertArrow(clang::Expr *expr);

  // Casts a value, of type from, if given, to qual_type.
  void ConvertComplexCast(clang::CastExpr *expr);

  void ConvertUnionCast(clang::ExplicitCastExpr *expr);

  void RegisterStartupFunction(const clang::FunctionDecl *decl);

  bool ConvertBitIntCast(clang::CastExpr *expr);

  void TruncateBitIntResult(const clang::Expr *expr, size_t start);

  std::string TruncateToBitInt(clang::QualType type, std::string value) const;

  virtual void ConvertCast(clang::QualType qual_type, clang::QualType from = {},
                           int line = __builtin_LINE());

  virtual bool ConvertCXXOperatorCallExpr(clang::CXXOperatorCallExpr *expr);

  std::string GetMappedAsString(clang::Expr *expr, clang::Expr **args = nullptr,
                                unsigned num_args = 0,
                                TempMaterializationCtx *ctx = nullptr);

  // The type that an argument is cast to if the program declares the parameter
  // of a library function as unsigned long and not as size_t, or empty.
  std::string GetWordCast(clang::Expr *expr, unsigned index);

  std::string ConvertPlaceholder(clang::Expr *expr, clang::Expr *arg,
                                 const PlaceholderCtx &ph_ctx);

  // Moves the value out of `arg`, leaving a default value behind.
  virtual std::string ConvertTake(clang::Expr *arg);

  // A copy of the object that ptr points to, by its copy constructor.
  virtual std::string ConvertCopyThroughPointer(const std::string &ptr);

  virtual std::string ConvertCloneThroughPointer(const std::string &ptr);

  // The place of `arg`, which is borrowed mutably by a rule.
  virtual std::string ConvertBorrowMut(clang::Expr *arg);

  // The construction of an object from the rvalue arg, by the constructor
  // that C++ picks, if it isn't a bitwise move.
  std::optional<std::string> ConvertMoveConstruction(clang::Expr *arg);
  std::optional<std::string> ConvertCopyConstruction(clang::Expr *arg);

  // The places that the arguments of the rule being converted are borrowed
  // through, with the names they are borrowed as, e.g., a pointer and the
  // closure parameter of its with_mut.
  std::vector<std::pair<std::string, std::string>> mut_borrows_;
  // Whether the last rule converted returned a place, rather than a pointer,
  // for a reference.
  bool returned_place_ = false;
  // The arguments of the rule being converted that are borrowed for the whole
  // call, with the names they are borrowed as.
  std::unordered_map<const clang::Expr *, std::string> borrowed_args_;

  // Whether the expression being converted borrows a value in a temporary,
  // e.g., a guard of a RefCell, which lives until the end of the statement.
  bool borrows_ = false;

  // The variables that arguments of rules are bound to.
  struct BoundVar {
    // Bound to the value, whose address is not taken, rather than to a
    // pointer.
    bool by_value = false;
    // The value, or the pointer, is moved into the body of the rule.
    bool moved = false;
  };
  std::unordered_map<const clang::VarDecl *, BoundVar> bound_vars_;

  // How var is bound to an argument of a rule, if it is.
  BoundVar GetBoundVar(const clang::VarDecl *var) const {
    auto it = bound_vars_.find(var);
    return it == bound_vars_.end() ? BoundVar() : it->second;
  }

  // Whether the body of rule evaluates argument n once.
  static bool UsedOnce(const TranslationRule::ExprRule &rule, unsigned n);

  // Updates the pointee using its previous value, borrowing it once.
  virtual std::string
  AssignPtrExpr(std::string_view ptr, clang::QualType type,
                llvm::function_ref<std::string(std::string_view)> value);

  std::string ConvertVariadicTail(clang::Expr *expr,
                                  llvm::ArrayRef<clang::Expr *> all_args);

  std::string ConvertForwardedArgs(clang::Expr *expr,
                                   llvm::ArrayRef<clang::Expr *> all_args,
                                   unsigned first);

  void ConvertInit(clang::QualType type, clang::Expr *init);

  virtual void ConvertConstructedValue(clang::QualType type,
                                       clang::CXXConstructExpr *ctor);

  // Marks for binding the arguments whose places can't be computed while the
  // rule borrows other arguments.
  virtual void BindPlacesBeforeBorrows(clang::Expr *,
                                       const TranslationRule::ExprRule &,
                                       llvm::ArrayRef<clang::Expr *>,
                                       std::vector<bool> &) {}

  bool CopiesReadObject(const clang::Expr *expr,
                        const TranslationRule::ExprRule &rule, unsigned n);

  static bool ModifiesArg(const TranslationRule::ExprRule &rule, unsigned n);

  // Whether an object that a rule modifies may be, or be borrowed with, one
  // that it reads.
  virtual bool MayModifyReadObject(const clang::Expr *modified,
                                   const clang::Expr *read);

  // The arguments of a rule to evaluate before its body, besides those bound
  // by argsToBind, e.g., so that they are not evaluated while the body
  // borrows another argument.
  virtual std::vector<bool>
  ArgsToEvaluateFirst(clang::Expr *expr, const TranslationRule::ExprRule &rule,
                      llvm::ArrayRef<clang::Expr *> args,
                      const std::vector<bool> &bind);

  // Whether expr discards the reference that its rule returns, so only the
  // statements before the reference are emitted.
  bool DiscardsRef(const clang::Expr *expr,
                   const TranslationRule::ExprRule &rule) const;

  // Borrows the arguments that the body of a rule borrows mutably and uses
  // more than once for the whole call, rather than once for each use.
  virtual void BorrowArgsForCall(clang::Expr *expr,
                                 const TranslationRule::ExprRule &rule,
                                 llvm::ArrayRef<clang::Expr *> args) {}

  // Whether the reference that a rule returns to arg, or to an element of it,
  // is made a pointer to it, rather than a place.
  virtual bool ReturnsPointerToArg(clang::Expr *arg);

  // A pointer to arg, or to its element at index, unless that is empty.
  virtual std::string ConvertPointerToArg(clang::Expr *arg,
                                          std::string_view index);

  virtual std::string ConvertMappedMethodCall(
      clang::Expr *expr, const TranslationRule::MethodCallFragment &mc,
      llvm::ArrayRef<clang::TemplateArgument> bindings,
      llvm::ArrayRef<clang::Expr *> args, TempMaterializationCtx *ctx);

  virtual std::string AccessLValueObject(clang::MemberExpr *member);

  virtual void ConvertGenericBinaryOperator(clang::BinaryOperator *expr);

  virtual bool IsReferenceType(const clang::Expr *expr) const;

  bool ExprMapsValueToPointer(const clang::CallExpr *expr) const;

  bool RecordDerivesCopy(clang::QualType type) const;
  // Whether the struct or union gets #[derive(Copy)].
  virtual bool RecordDerivesCopyTrait(const clang::RecordDecl *decl) const;

  bool IsPassThroughRule(clang::Expr *expr);

  // Whether the rule of expr takes its argument number index, arg, a container
  // in C++, as a pointer to its elements rather than to the container.
  virtual bool ParamIsElementPtr(clang::Expr * /*expr*/, clang::Expr * /*arg*/,
                                 unsigned /*index*/) {
    return false;
  }

  bool RecordHasCopyableFields(const clang::RecordDecl *decl) const;

  bool ShouldReplaceWithMappedBody(const clang::ValueDecl *decl) const;

  std::string *rs_code_;
  clang::ASTContext &ctx_;
  std::unique_ptr<clang::MangleContext> mangle_context_;

  // The results of SplitCallChain.
  std::unordered_map<const clang::Stmt *, clang::Stmt *> split_chains_;
  // The variables that must be stored in a Value, as pointers to them are
  // made. Computed on first use, if not given.
  std::shared_ptr<const BoxedVars> boxed_vars_;
  // The parts of the library headers to translate. Computed on first use.
  // For the next constructor of a class with virtual bases, the argument that
  // says whether it constructs a complete object, or null if it does.
  const char *base_constructor_arg_ = nullptr;
  std::shared_ptr<const LibraryUses> library_uses_;
  clang::FunctionDecl *curr_function_ = nullptr;
  clang::Expr *return_value_ = nullptr;
  bool in_function_formals_ = false;

  std::string ufcs_receiver_;

  bool in_const_initializer_ = false;
  bool constant_evaluated_ = false;
  std::optional<bool> autoref_mut_;

  // Whether continue exits 'for_body to run the for-loop increment.
  bool continue_for_ = false;
  std::vector<clang::QualType> curr_init_type_;

  // Breaks in a for body must leave the loop, not just the labeled body.
  // A switch! macro owns plain breaks; a plain match uses 'switch.
  const char *break_label_ = "";

  // The body of a try block, which is a closure that returns how it is left.
  struct TryBody {
    const clang::FunctionDecl *function;
    bool returns = false;
    bool breaks = false;
    bool continues = false;
    // None for the body of a coroutine.
    const clang::CXXTryStmt *stmt;
    std::vector<const clang::LabelDecl *> gotos;
  };
  // The arms of a match for what the body of a closure does after it.
  void EmitFlowArms(const TryBody &body, std::string_view variant);
  TryBody *try_body_ = nullptr;
  // The destructor whose body is a block that a return leaves.
  const clang::FunctionDecl *destructor_block_ = nullptr;
  // Those that a break and a continue leave, if any.
  TryBody *break_try_ = nullptr;
  TryBody *continue_try_ = nullptr;

  // The labels that a break and a continue of a flattened statement jump to.
  std::string break_goto_;
  size_t break_scope_ = 0;
  size_t continue_scope_ = 0;
  // The hoisted objects in scope that have a destructor, which a guard that is
  // hoisted too calls.
  std::vector<const clang::VarDecl *> scoped_objects_;
  std::unordered_set<const clang::VarDecl *> hoisted_guards_;
  std::string continue_goto_;
  unsigned num_labels_ = 0;
  // The labels of the cases of the flattened switches.
  std::unordered_map<const clang::SwitchCase *, std::string> case_labels_;

  // Local variables hoisted outside a goto_block so that all labels can see and
  // use the variables.
  std::unordered_set<const clang::VarDecl *> hoisted_decls_;
  // Whether the declaration of a variable is emitted before its place, where
  // the length of its array is not known.
  bool hoisting_ = false;
  // The value of the statement expression that a goto block is in, if any.
  const clang::Stmt *block_value_ = nullptr;
  // The variable whose initializer, which reads it, is being converted.
  const clang::VarDecl *self_reading_var_ = nullptr;
  // Whether a value gives back what it borrows before it is written.
  bool gives_back_borrows_ = false;

  // A call whose result a field is read from, e.g., `f(g()).x`, and the
  // bindings of the temporaries of its arguments, which the read is in the
  // block of, so that they are alive during it.
  struct FieldReadCall {
    const clang::Expr *call;
    std::string temporary_bindings;
  };
  FieldReadCall *field_read_call_ = nullptr;
  // Whether the bindings of temps, of the arguments of call, are deferred to
  // the read of a field of its result.
  bool DeferTemporaries(const clang::Expr *call,
                        const TempMaterializationCtx *temps);
  bool IsCopiedInBlock(const clang::CallExpr *expr,
                       const TempMaterializationCtx *temps);

  void ConvertCoroutine(clang::FunctionDecl *decl,
                        const clang::CoroutineBodyStmt *body);

  // A guard that deletes the object that a coroutine allocated.
  std::string ConvertOwnedObject(std::string_view name,
                                 clang::Expr *allocation);

  bool ConvertSuspension(clang::CoroutineSuspendExpr *expr);

  // Clones a pointer that a closure takes, unless it is copied.
  virtual std::string CloneCapture(std::string_view name) const;

  // The variables that refer to the awaiters of suspensions.
  std::unordered_map<const clang::OpaqueValueExpr *, clang::Expr *> awaiters_;
  unsigned num_awaiters_ = 0;
  bool in_final_suspend_ = false;

  // The indices of the array init loops being converted, which copy arrays
  // element by element, e.g., in implicit copy constructors, and the number
  // of loops outside each of them, whose indices their common expressions
  // use.
  std::vector<std::string> array_init_indices_;
  std::unordered_map<const clang::OpaqueValueExpr *, unsigned>
      array_init_outer_depth_;

  unsigned materialized_temp_id_ = 0;
  std::string NewTempName() {
    return std::format("__tmp_{}", materialized_temp_id_++);
  }
  // A static variable, whose name no other one of any file may have, or a local
  // one, which can't shadow it.
  static inline unsigned static_temp_id_ = 0;
  std::string NewStaticTempName() {
    return std::format("__static_tmp_{}", static_temp_id_++);
  }
  std::string *materialized_temp_bindings_ = nullptr;

  // The variable whose initializer is converted, which extends the lifetime
  // of the temporaries bound to its reference to its own.
  const clang::VarDecl *extending_decl_ = nullptr;
  bool IsExtendedTemporary(const clang::Expr *expr) const {
    auto *temp = clang::dyn_cast_or_null<clang::MaterializeTemporaryExpr>(expr);
    return temp && extending_decl_ &&
           temp->getExtendingDecl() == extending_decl_;
  }
  bool inline_temporaries_ = false;
  // The expression is translated to a statement or a block that ends before
  // the full-expression, and its temporaries may be used after it.
  bool temporaries_outlive_block_ = false;

  // Whether the type of a null pointer can't be inferred.
  bool names_null_type_ = false;

  // Owning temporaries needed by references bound before a rule expansion.
  std::string *full_expression_temporaries_ = nullptr;
  // The same for the initializer of a member that no full-expression surrounds,
  // whose arguments may need a temporary only in Rust.
  std::string *initializer_temporaries_ = nullptr;
  // Whether the placeholders of the rule being converted put the temporaries
  // of their arguments in place.
  bool rule_temporaries_in_place_ = false;

  struct InPlaceConstruct {
    const clang::Expr *expr = nullptr;
    std::string receiver;
    std::optional<std::string> *object_tail = nullptr;
  };
  InPlaceConstruct in_place_;

  // The references to the objects and arrays that expressions use repeatedly.
  llvm::DenseMap<const clang::OpaqueValueExpr *, clang::Expr *> opaque_objects_;

  // The type to allocate the object of the next new expression of, which
  // converts the pointer to it to a pointer to that type.
  std::optional<clang::QualType> new_pointee_;

  // Converts a full expression with convert, in a block that declares the
  // temporaries that live through it, if there are any.
  void ConvertFullExpression(llvm::function_ref<void()> convert);
  // The same for a part of one, unless there is no enclosing one.
  void ConvertInFullExpression(llvm::function_ref<void()> convert);

  void ConstructInPlace(clang::Expr *init, std::string receiver);

  void ConvertIntoStorage(clang::Expr *expr, std::string receiver,
                          std::optional<std::string> *object_tail = nullptr);

  bool ForwardsStorage(const clang::Expr *expr, const clang::Expr *operand);

  void ConvertConditionalIntoStorage(clang::ConditionalOperator *expr);

  void BuildOrWriteIntoStorage(clang::QualType type, clang::Expr *expr,
                               std::string_view receiver);

  virtual void ConvertStoredValue(clang::QualType type, clang::Expr *expr);

  void ConvertInitListIntoStorage(const clang::InitListExpr *list,
                                  std::string_view receiver);

  void ConvertArrayConstructIntoStorage(clang::CXXConstructExpr *expr,
                                        clang::QualType type,
                                        std::string_view receiver);

  void ConvertElementsIntoStorage(
      std::string_view receiver, uint64_t begin, uint64_t end,
      const std::function<void(std::string_view)> &element);

  bool ConvertInBlockStorage(clang::Expr *producer);

  bool ConstructsVarInPlace(clang::VarDecl *decl);

  void EmitLocalObject(clang::VarDecl *decl);
  class HoistMaterializedTempBindings {
    Converter &c;
    std::string *prev;
    std::string bindings;
    std::optional<Buffer> buf;
    bool as_block;

  public:
    explicit HoistMaterializedTempBindings(Converter &c, bool as_block = false)
        : c(c), prev(c.materialized_temp_bindings_), buf(c),
          as_block(as_block) {
      c.materialized_temp_bindings_ = &bindings;
    }
    bool empty() const { return bindings.empty(); }
    ~HoistMaterializedTempBindings() {
      c.materialized_temp_bindings_ = prev;
      std::string body = std::move(*buf).str();
      buf.reset();

      if (as_block && !bindings.empty()) {
        c.StrCat('{', bindings, body, '}');
        return;
      }
      c.StrCat(bindings, body);
    }
    HoistMaterializedTempBindings(const HoistMaterializedTempBindings &) =
        delete;
    HoistMaterializedTempBindings &
    operator=(const HoistMaterializedTempBindings &) = delete;
  };

  static std::unordered_set<std::string> decl_ids_;

  // A definition in place of one that no file of the program has.
  struct Undefined {
    std::string name;
    std::string code;
    bool is_library_constant = false;
  };
  static inline std::map<std::string, Undefined> undefined_;
  static inline std::unordered_set<std::string> defined_names_;
  // The declarations that the code that is converted refers to.
  llvm::SetVector<const clang::ValueDecl *> references_;
  // Those of them that are constants of the library whose objects are used.
  llvm::SmallPtrSet<const clang::ValueDecl *, 4> library_constants_;

  // Whether the variable that is converted stands for an undefined one.
  bool is_undefined_ = false;

  void NoteReferences(clang::Stmt *stmt);
  // Notes that generated code may call the function.
  void NoteReference(const clang::FunctionDecl *function);
  void NoteDefinition(std::string name);
  // Returns the name with the one of the class, and sets name without it.
  std::string ConvertUndefinedFunction(clang::FunctionDecl *function,
                                       std::string &name);

  // The functions of the main file, which are only in decl_ids_ for the files
  // that are converted later.
  std::vector<std::string> main_file_ids_;
  llvm::DenseSet<const clang::FunctionDecl *> converted_instances_;

  class RecordIndex {
  public:
    void MarkReferenced(std::string name) {
      entries_.try_emplace(std::move(name), false);
    }
    // Returns false if `name` is already defined; otherwise marks it and
    // returns true.
    bool MarkDefined(const std::string &name) {
      bool &defined = entries_[name];
      if (defined) {
        return false;
      }
      defined = true;
      return true;
    }
    template <typename F> void ForEachUndefined(F &&f) const {
      for (const auto &[name, defined] : entries_) {
        if (!defined) {
          f(name);
        }
      }
    }

  private:
    // record name -> true if a definition has been emitted, false if only
    // referenced.
    std::unordered_map<std::string, bool> entries_;
  };
  static RecordIndex record_decls_;
  struct DeferredBlock {
    std::string header;
    std::string body;
  };
  static std::map<std::string, DeferredBlock> deferred_impls_;
  // The constructors selected by C++ arguments that are the same in Rust.
  static std::map<std::string, std::map<std::string, size_t>> overloads_;

  static DeferredBlock &DeferredImpl(std::string header);

  static std::map<std::string, std::map<std::string, const RecordTrait *>>
      declared_record_traits_;
  static std::set<std::pair<std::string, std::string>> converted_record_traits_;

  // The number of records that are nested in each other as bases or members.
  size_t GetRecordDepth(const clang::RecordDecl *decl);
  static size_t max_record_depth_;

  void DeclareRecordTraits(const clang::CXXRecordDecl *decl);

  static void EmitDeferredBlock(const DeferredBlock &block, std::string &out);

  DeferredBlock &VirtualMethodsFor(const clang::CXXRecordDecl *decl);

  std::string hoisted_records_;
  // The default argument or initializer that uses each source location, and
  // each default expression nested in it.
  llvm::DenseMap<const clang::Expr *, const clang::Expr *> default_exprs_;
  // The unions of std::aligned_storage that the program uses.
  llvm::SetVector<clang::CXXRecordDecl *> aligned_storages_;

  enum class ExprKind : uint8_t {
    Callee,
    LValue,
    RValue,
    FreshRValue,
    XValue,
    AddrOf,
    Object,
    Void,
  };

  bool isLValue() const;
  bool isRValue() const;
  bool isFreshRValue() const;
  bool isXValue() const;
  bool isAddrOf() const;
  bool isObject() const;
  bool isVoid() const;
  bool isCallee() const;

  struct PushExprKind {
    Converter &c;
    bool pushed;
    PushExprKind(Converter &c, ExprKind k, bool enabled = true,
                 const char *file = __builtin_FILE(),
                 int line = __builtin_LINE());
    ~PushExprKind() {
      if (pushed) {
        c.curr_expr_kind_.pop_back();
      }
    }
  };

  // Whether the converted expression evaluates to a new value, which can be
  // moved, rather than to an existing one, which must be copied.
  enum class ComputedExprType : uint8_t {
    Fresh,
    Read,
    NotFresh,
    Unknown,
    Pending,
  };
  ComputedExprType computed_expr_type_ = ComputedExprType::Unknown;

  bool isFresh() const {
    return computed_expr_type_ == ComputedExprType::Fresh ||
           computed_expr_type_ == ComputedExprType::Read;
  }

  bool isRead() const { return computed_expr_type_ == ComputedExprType::Read; }

  void MarkFresh() { computed_expr_type_ = ComputedExprType::Fresh; }
  void MarkRead() { computed_expr_type_ = ComputedExprType::Read; }
  void MarkNotFresh() { computed_expr_type_ = ComputedExprType::NotFresh; }
  // Emits str, which evaluates to a new value.
  void EmitFresh(std::string_view str);
  // str, cloned unless the expression it was converted from is fresh.
  std::string MakeFresh(std::string str);
  // A read of a value of the given type is fresh if the value is copied.
  void SetValueFreshness(clang::QualType type);

  std::string ConvertLValue(clang::Expr *expr);
  std::string
  ConvertRValue(clang::Expr *expr,
                std::optional<clang::QualType> implicit_convert_to = {},
                int line = __builtin_LINE());
  virtual std::string
  ConvertFreshRValue(clang::Expr *expr,
                     std::optional<clang::QualType> implicit_convert_to = {});
  virtual std::string
  ConvertFreshPointer(clang::Expr *expr,
                      std::optional<clang::QualType> implicit_convert_to = {});
  virtual std::string ConvertFreshObject(clang::Expr *expr);

  // A pointer to arg, cast to param_type unless it is empty, which is
  // converted to implicit_convert_to if it is a temporary.
  virtual std::string
  ConvertPointerReceiver(clang::Expr *arg, std::string_view param_type,
                         std::optional<clang::QualType> implicit_convert_to);

  // A pointer to the elements of the container arg.
  virtual std::string ConvertElementPtr(clang::Expr *arg);

  struct Temporary {
    std::string name;
    std::string binding;
    std::string ref;
    std::string expression;

    std::string Expression() const {
      if (!expression.empty()) {
        return expression;
      }
      return binding.empty() ? ref : std::format("{{ {} {} }}", binding, ref);
    }
  };

  Temporary CreateTemporary(clang::Expr *init, clang::QualType bound_type);

  void CreateTemporaryOfGuardedStatic(Temporary &temporary, clang::Expr *init,
                                      clang::QualType bound_type);

  virtual std::string GuardedStaticTemporaryPointer(std::string_view name,
                                                    clang::QualType type,
                                                    bool in_place);

  virtual std::string TemporaryType(clang::QualType type);

  virtual std::string TemporaryValue(clang::Expr *init,
                                     clang::QualType bound_type);

  virtual std::string TemporaryPointer(std::string_view name,
                                       clang::QualType type, bool is_static);

  // Converts a pointer to an array to one to an array of unknown bound.
  virtual std::string ToUnboundedArray(std::string pointer,
                                       clang::QualType array);

  virtual std::string TemporaryReferencePointer(std::string pointer,
                                                clang::QualType type);

  std::string
  ConvertPointer(clang::Expr *expr,
                 std::optional<clang::QualType> implicit_convert_to = {},
                 int line = __builtin_LINE());

  virtual const char *GetPointerDerefPrefix(clang::QualType pointee_type);

  TempMaterializationCtx CollectRefBindingTempArgs(clang::CallExpr *expr);

  bool IsCastRedundantInRust(clang::Expr *expr, clang::QualType target_type);

private:
  // Warns, once per declaration, that decl belongs to a library but has no
  // translation rule, so that the generated code can't use it.
  // Whether the function of C, which has no translation rule, can be called
  // with the values that the model has for its arguments.
  // The name of the function that calls it, whose definition is added to
  // foreign_functions_.
  std::string GetForeignFunction(const clang::FunctionDecl *function);

  static std::string foreign_functions_;
  void WarnIfUnmapped(const clang::NamedDecl *decl);

  // Reports an error at the source code being converted, and exits.
  [[noreturn]] void ReportUnsupported(const llvm::Twine &message);

  clang::SourceLocation curr_loc_;
  std::unordered_set<const clang::Decl *> unmapped_decls_;

  std::string getIntegerLiteral(clang::IntegerLiteral *expr, bool incl_type,
                                const clang::QualType *type = nullptr);
  const char *keyword_unsafe_;
  const std::vector<RuleRegistry::RequirementImpl> *requirements_ = nullptr;
  // Those that a call passes a tuple of arguments to.
  std::unordered_set<const RuleRegistry::RequirementImpl *> forwarded_to_;
  const char *keyword_mut_;
  std::vector<ExprKind> curr_expr_kind_;
  static std::unordered_map<std::string, std::string> inner_structs_;
  static std::unordered_set<std::string> globals_;
  static std::vector<std::string> global_inits_;
  // The initializers that run before the others, as those of constants do.
  static std::vector<std::string> constant_inits_;
  // The calls of the functions with the attribute constructor, by priority.
  static std::multimap<uint64_t, std::string> early_inits_;
  // The registrations of the functions with the attribute destructor.
  static std::multimap<uint64_t, std::string> final_calls_;
  static constexpr uint64_t kDefaultPriority = 65535;
  // The place in global_inits_ of the next function of this file with the
  // attribute constructor.
  size_t startup_functions_ = global_inits_.size();
  // The variables that hold the values that a ?: b gives twice.
  std::unordered_map<const clang::OpaqueValueExpr *, std::string>
      opaque_values_;
  // The variables that the initializers of variables refer to.
  static std::unordered_map<std::string, std::vector<std::string>>
      global_references_;
  GlobalDependencies global_dependencies_;
  // Whether the variable that is converted gets its value after it is defined.
  bool stores_global_later_ = false;

  // Whether the initializer of the static variable takes the value from the
  // declaration, which computes it.
  bool takes_static_value_ = false;

  // The static local variables whose initializers refer to them.
  std::unordered_set<const clang::VarDecl *> self_referential_statics_;
  clang::Sema *sema_ = nullptr;
};
} // namespace cpp2rust
