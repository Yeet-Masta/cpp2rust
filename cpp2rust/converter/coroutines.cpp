// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The body of a coroutine becomes an async block, which the runtime polls when
// the coroutine is resumed; see libcc2rs/src/coroutine.rs.

#include "converter/coroutines.h"

#include <clang/AST/ExprCXX.h>
#include <clang/AST/RecursiveASTVisitor.h>

#include "converter/converter.h"
#include "converter/converter_lib.h"

namespace cpp2rust {
namespace {
constexpr const char *kFrame = "__frame";

class CoroutineVisitor : public clang::RecursiveASTVisitor<CoroutineVisitor> {
public:
  explicit CoroutineVisitor(clang::ASTContext &ctx) : ctx_(ctx) {}

  bool shouldVisitTemplateInstantiations() const { return true; }

  bool TraverseDecl(clang::Decl *decl) {
    if (!ForEachHiddenSpecialization(
            decl, [&](clang::Decl *spec) { return TraverseDecl(spec); })) {
      return false;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  // The call operators of a generic lambda.
  bool VisitLambdaExpr(clang::LambdaExpr *expr) {
    auto *lambda = expr->getLambdaClass();
    if (lambda->isGenericLambda() && !lambda->isDependentContext()) {
      ForEachLambdaCallOperator(
          lambda, [&](clang::CXXMethodDecl *method) { TraverseDecl(method); });
    }
    return true;
  }

  bool VisitFunctionDecl(clang::FunctionDecl *decl) {
    // The promise may be initialized with the parameters that have no name.
    auto *body =
        decl->doesThisDeclarationHaveABody() ? GetCoroutineBody(decl) : nullptr;
    if (!body || decl->isDependentContext()) {
      return true;
    }
    auto param = decl->param_begin();
    for (auto *move : body->getParamMoves()) {
      auto *var = clang::cast<clang::VarDecl>(
          clang::cast<clang::DeclStmt>(move)->getSingleDecl());
      if (!(*param)->getDeclName()) {
        auto &name =
            ctx_.Idents.get(std::format("_a{}", param - decl->param_begin()));
        (*param)->setDeclName(&name);
        const_cast<clang::VarDecl *>(var)->setDeclName(&name);
      }
      params_.emplace(var, *param++);
    }
    // Rather than with their copies, which are the parameters in Rust.
    return TraverseStmt(body->getPromiseDecl()->getInit());
  }

  bool VisitCoroutineBodyStmt(clang::CoroutineBodyStmt *stmt) {
    auto *promise = stmt->getPromiseDecl();
    auto type = promise->getType();
    if (type->isDependentType() || type->isReferenceType()) {
      return true;
    }
    promise->setInit(MakeDeref(ctx_, MakeNew(ctx_, type, promise->getInit())));
    promise->setType(ctx_.getLValueReferenceType(type));
    return true;
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    if (auto param = params_.find(expr->getDecl()); param != params_.end()) {
      expr->setDecl(param->second);
    }
    return true;
  }

private:
  clang::ASTContext &ctx_;
  // The parameters by the copies of them that clang makes.
  std::unordered_map<const clang::ValueDecl *, clang::ParmVarDecl *> params_;
};
} // namespace

void PrepareCoroutines(clang::ASTContext &ctx) {
  if (ctx.getLangOpts().CPlusPlus20) {
    CoroutineVisitor(ctx).TraverseDecl(ctx.getTranslationUnitDecl());
  }
}

const clang::CoroutineBodyStmt *
GetCoroutineBody(const clang::FunctionDecl *function) {
  return function ? clang::dyn_cast_or_null<clang::CoroutineBodyStmt>(
                        function->getBody())
                  : nullptr;
}

bool MaySuspend(const clang::Stmt *stmt) {
  if (!stmt) {
    return false;
  }
  if (clang::isa<clang::CoroutineSuspendExpr>(stmt)) {
    return true;
  }
  if (auto *lambda = clang::dyn_cast<clang::LambdaExpr>(stmt)) {
    return llvm::any_of(lambda->capture_inits(), MaySuspend);
  }
  return llvm::any_of(stmt->children(), MaySuspend);
}

std::string Converter::CloneCapture(std::string_view) const { return ""; }

std::string Converter::ConvertOwnedObject(std::string_view name,
                                          clang::Expr *allocation) {
  auto type = allocation->getType();
  auto *var = clang::VarDecl::Create(
      ctx_, curr_function_, {}, {}, &ctx_.Idents.get(name), type,
      ctx_.getTrivialTypeSourceInfo(type), clang::SC_None);
  auto *ref = clang::DeclRefExpr::Create(ctx_, {}, {}, var, false,
                                         clang::SourceLocation(), type,
                                         clang::VK_LValue);
  auto *pointer = clang::ImplicitCastExpr::Create(
      ctx_, type, clang::CK_LValueToRValue, ref, nullptr, clang::VK_PRValue,
      clang::FPOptionsOverride());
  auto *deletion = new (ctx_) clang::CXXDeleteExpr(
      ctx_.VoidTy, /*GlobalDelete=*/false, /*ArrayForm=*/false,
      /*ArrayFormAsWritten=*/false, /*UsualArrayDeleteWantsSize=*/false,
      /*OperatorDelete=*/nullptr, pointer, clang::SourceLocation());
  bound_vars_[var] = {.by_value = true};
  std::string str;
  {
    Buffer buf(*this);
    PushExprKind push(*this, ExprKind::Void);
    Convert(deletion);
    str = std::move(buf).str();
  }
  return std::format("let _owned_{} = ::libcc2rs::coroutine::OnDrop::new({{ "
                     "{} move || {} {{ {}; }} }});",
                     name, CloneCapture(name), keyword_unsafe_, str);
}

void Converter::ConvertCoroutine(clang::FunctionDecl *decl,
                                 const clang::CoroutineBodyStmt *body) {
  // The copies of the parameters that are objects are in the frame, like the
  // promise. The others are moved into the block.
  std::string owned;
  auto param = decl->param_begin();
  for (auto *move : body->getParamMoves()) {
    auto *var = const_cast<clang::VarDecl *>(clang::cast<clang::VarDecl>(
        clang::cast<clang::DeclStmt>(move)->getSingleDecl()));
    auto type = var->getType();
    auto name = GetNamedDeclAsString(*param++);
    if (type->isReferenceType() || !UsesReturnSlot(type)) {
      owned += std::format("let _ = &{};", name);
      continue;
    }
    auto *allocation = MakeNew(ctx_, type, var->getInit());
    StrCat(std::format("let {} = {};", name, ConvertFreshRValue(allocation)));
    owned = ConvertOwnedObject(name, allocation) + owned;
  }

  auto *promise = body->getPromiseDecl();
  auto promise_name = GetNamedDeclAsString(promise);
  auto *allocation =
      clang::cast<clang::UnaryOperator>(promise->getInit())->getSubExpr();
  ConvertFullExpression([&] {
    StrCat(std::format("let {} = {};", promise_name,
                       ConvertFreshRValue(allocation)));
  });
  owned += ConvertOwnedObject(promise_name, allocation);
  auto *address = clang::ImplicitCastExpr::Create(
      ctx_, ctx_.VoidPtrTy, clang::CK_BitCast,
      clang::UnaryOperator::Create(
          ctx_,
          clang::DeclRefExpr::Create(
              ctx_, {}, {}, promise, false, clang::SourceLocation(),
              promise->getType().getNonReferenceType(), clang::VK_LValue),
          clang::UO_AddrOf,
          ctx_.getPointerType(promise->getType().getNonReferenceType()),
          clang::VK_PRValue, clang::OK_Ordinary, clang::SourceLocation(), false,
          clang::FPOptionsOverride()),
      nullptr, clang::VK_PRValue, clang::FPOptionsOverride());
  StrCat(std::format("let {} = ::libcc2rs::coroutine::Handle::create({});",
                     kFrame, ConvertFreshRValue(address)));

  // The object that the function returns is made before the coroutine starts,
  // but is converted to the type of the function when it is suspended first.
  auto return_type = decl->getReturnType();
  auto *ret = clang::cast_or_null<clang::ReturnStmt>(body->getReturnStmt());
  bool returns_object = false;
  if (auto *object = body->getResultDecl()) {
    Convert(object);
  } else if (return_type->isVoidType()) {
    ConvertFullExpression([&] { Convert(body->getReturnValueInit()); });
    StrCat(token::kSemiColon);
  } else if (UsesReturnSlot(return_type)) {
    InitializeReturnSlot(return_type, ret->getRetValue());
  } else {
    returns_object = true;
    std::string value;
    {
      Buffer buf(*this);
      {
        HoistMaterializedTempBindings hoist_temps(*this, /*as_block=*/true);
        ConvertVarInit(return_type, ret->getRetValue());
      }
      value = std::move(buf).str();
    }
    StrCat(std::format("let __object = {};", value));
  }

  std::string block;
  {
    Buffer buf(*this);
    StrCat(owned);
    Convert(body->getInitSuspendStmt());
    StrCat(token::kSemiColon);
    {
      TryBody flow{.function = curr_function_, .stmt = nullptr};
      ScopedValue in_try(try_body_, &flow);
      StrCat("let __result = ::libcc2rs::coroutine::catch::<()>("
             "&[\"...\"], async {",
             keyword_unsafe_, "{");
      ConvertBody(body->getBody());
      Convert(body->getFallthroughHandler());
      StrCat("; ::libcc2rs::Flow::Next } }).await;");
    }
    StrCat("if let Err(__caught) = __result");
    {
      PushBrace handler(*this);
      StrCat(std::format(
          "::libcc2rs::coroutine::unhandled(&{}, __caught, || {} {{", kFrame,
          keyword_unsafe_));
      Convert(body->getExceptionHandler());
      StrCat("; }).await;");
    }
    ScopedValue final_suspend(in_final_suspend_, true);
    Convert(body->getFinalSuspendStmt());
    StrCat(token::kSemiColon);
    block = std::move(buf).str();
  }
  StrCat(std::format("::libcc2rs::coroutine::start(&{}, {{ {} async move {{ {} "
                     "{{ {} }} }} }});",
                     kFrame, CloneCapture(kFrame), keyword_unsafe_, block));

  if (body->getResultDecl()) {
    Convert(ret);
  } else if (returns_object) {
    StrCat("__object");
  }
}

bool Converter::ConvertSuspension(clang::CoroutineSuspendExpr *expr) {
  auto *common = expr->getCommonExpr();
  auto *resume = expr->getResumeExpr();
  auto loc = expr->getKeywordLoc();
  auto type = ctx_.getLValueReferenceType(common->getType());
  auto *awaiter = clang::VarDecl::Create(
      ctx_, curr_function_, loc, loc,
      &ctx_.Idents.get(std::format("__awaiter_{}", num_awaiters_++)), type,
      ctx_.getTrivialTypeSourceInfo(type), clang::SC_None);
  auto name = GetNamedDeclAsString(awaiter);
  awaiters_[expr->getOpaqueValue()] = clang::DeclRefExpr::Create(
      ctx_, {}, {}, awaiter, false, loc, common->getType(), clang::VK_LValue);

  std::string prelude;
  {
    // Those of the common expression live until the end of the full expression.
    ScopedValue outlive(temporaries_outlive_block_, true);
    prelude = std::format("let {}: {} = {};", name, ToString(type),
                          ConvertFreshPointer(common));
  }
  bool last = in_final_suspend_;
  {
    ScopedValue final_suspend(in_final_suspend_, false);
    prelude +=
        std::format("if !({})", ConvertFreshRValue(expr->getReadyExpr()));
    auto suspend = ConvertFreshRValue(expr->getSuspendExpr());
    switch (expr->getSuspendReturnType()) {
    case clang::CoroutineSuspendExpr::SuspendReturnType::SuspendVoid:
      suspend += "; ::libcc2rs::coroutine::Resumption::Suspend";
      break;
    case clang::CoroutineSuspendExpr::SuspendReturnType::SuspendBool:
      suspend = std::format("::libcc2rs::coroutine::Resumption::suspend_if({})",
                            suspend);
      break;
    case clang::CoroutineSuspendExpr::SuspendReturnType::SuspendHandle:
      suspend = std::format("::libcc2rs::coroutine::Resumption::Transfer({})",
                            suspend);
      break;
    }
    prelude += std::format(
        "{{ let __await_suspend = {{ {}{} move || {} {{ {} }} }}; "
        "::libcc2rs::coroutine::suspend{}(&{}, __await_suspend).await; }}",
        CloneCapture(name), CloneCapture(kFrame), keyword_unsafe_, suspend,
        last ? "_last" : "", kFrame);
  }

  if (ForwardsStorage(expr, resume) || !resume->isGLValue() || isVoid()) {
    StrCat('{', prelude);
    Convert(resume);
    StrCat('}');
    return false;
  }
  auto pointer =
      std::format("{{ {} {} }}", prelude, ConvertFreshPointer(resume));
  if (isAddrOf()) {
    EmitFresh(pointer);
  } else {
    EmitPointee(std::format("({})", pointer), expr->getType(), /*fresh=*/true);
  }
  return false;
}

bool Converter::VisitCoawaitExpr(clang::CoawaitExpr *expr) {
  return ConvertSuspension(expr);
}

bool Converter::VisitCoyieldExpr(clang::CoyieldExpr *expr) {
  return ConvertSuspension(expr);
}

bool Converter::VisitCoreturnStmt(clang::CoreturnStmt *stmt) {
  if (auto *operand = stmt->getOperand();
      operand && operand->getType()->isVoidType() &&
      !clang::isa<clang::InitListExpr>(operand)) {
    ConvertFullExpression([&] {
      PushExprKind push(*this, ExprKind::Void);
      Convert(operand);
    });
    StrCat(token::kSemiColon);
  }
  ConvertFullExpression([&] {
    PushExprKind push(*this, ExprKind::Void);
    Convert(stmt->getPromiseCall());
  });
  StrCat(token::kSemiColon);
  ConvertReturn(nullptr);
  StrCat(token::kSemiColon);
  return false;
}
} // namespace cpp2rust
