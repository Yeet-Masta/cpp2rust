// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/threads.h"

#include <clang/AST/Expr.h>
#include <clang/AST/RecursiveASTVisitor.h>
#include <llvm/ADT/StringSet.h>

namespace cpp2rust {
namespace {
class ThreadVisitor : public clang::RecursiveASTVisitor<ThreadVisitor> {
public:
  bool TraverseDecl(clang::Decl *decl) {
    // The wrappers of the standard library, which are in most programs.
    if (auto *function = llvm::dyn_cast_or_null<clang::FunctionDecl>(decl);
        function && function->getIdentifier() &&
        function->getName().starts_with("__gthread_")) {
      return true;
    }
    return RecursiveASTVisitor::TraverseDecl(decl);
  }

  bool VisitDeclRefExpr(clang::DeclRefExpr *expr) {
    auto *function = llvm::dyn_cast<clang::FunctionDecl>(expr->getDecl());
    if (function && function->getIdentifier()) {
      auto name = function->getName();
      uses_threads_ |=
          name == "pthread_create" || name == "__cpp2rust_timer_create_thread";
      uses_cancellation_ |= name == "pthread_cancel";
    }
    return true;
  }

  bool UsesThreads() const { return uses_threads_; }

  bool UsesCancellation() const { return uses_cancellation_; }

private:
  bool uses_threads_ = false;
  bool uses_cancellation_ = false;
};

bool uses_threads = false;
bool uses_cancellation = false;
} // namespace

void CollectThreads(clang::ASTContext &ctx) {
  ThreadVisitor visitor;
  visitor.TraverseDecl(ctx.getTranslationUnitDecl());
  uses_threads |= visitor.UsesThreads();
  uses_cancellation |= visitor.UsesCancellation();
}

bool UsesThreads() { return uses_threads; }

bool UsesCancellation() { return uses_cancellation; }

bool IsCancellationPoint(const clang::FunctionDecl *function) {
  static const llvm::StringSet<> points = {"accept",
                                           "accept4",
                                           "clock_nanosleep",
                                           "close",
                                           "connect",
                                           "creat",
                                           "epoll_wait",
                                           "fdatasync",
                                           "fsync",
                                           "lockf",
                                           "mq_receive",
                                           "mq_send",
                                           "mq_timedreceive",
                                           "mq_timedsend",
                                           "msgrcv",
                                           "msgsnd",
                                           "msync",
                                           "nanosleep",
                                           "open",
                                           "openat",
                                           "pause",
                                           "poll",
                                           "ppoll",
                                           "pread",
                                           "pselect",
                                           "pthread_cond_clockwait",
                                           "pthread_cond_timedwait",
                                           "pthread_cond_wait",
                                           "pthread_join",
                                           "pwrite",
                                           "read",
                                           "readv",
                                           "recv",
                                           "recvfrom",
                                           "recvmsg",
                                           "select",
                                           "sem_timedwait",
                                           "sem_wait",
                                           "send",
                                           "sendmsg",
                                           "sendto",
                                           "sigsuspend",
                                           "sigtimedwait",
                                           "sigwait",
                                           "sigwaitinfo",
                                           "sleep",
                                           "system",
                                           "tcdrain",
                                           "usleep",
                                           "wait",
                                           "wait3",
                                           "wait4",
                                           "waitid",
                                           "waitpid",
                                           "write",
                                           "writev"};
  return function->isExternC() && function->getIdentifier() &&
         points.contains(function->getName());
}

bool IsThreadLocal(const clang::VarDecl *decl) {
  return UsesThreads() && decl &&
         decl->getTLSKind() != clang::VarDecl::TLS_None;
}
} // namespace cpp2rust
