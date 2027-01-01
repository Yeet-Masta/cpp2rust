// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// GNU inline assembly for x86-64, which becomes the asm! macro of Rust, in the
// AT&T syntax too. The refcount model only translates instructions that can't
// access other memory than their operands, which are copied for them.

#include <clang/AST/Decl.h>
#include <clang/AST/DeclCXX.h>
#include <clang/AST/Expr.h>
#include <clang/AST/Mangle.h>
#include <clang/AST/Stmt.h>
#include <clang/Basic/TargetInfo.h>
#include <llvm/ADT/StringExtras.h>
#include <llvm/ADT/StringSet.h>
#include <llvm/ADT/StringSwitch.h>

#include <format>
#include <optional>
#include <string>
#include <vector>

#include "converter/converter.h"
#include "converter/converter_lib.h"

namespace cpp2rust {
namespace {
struct AsmOperand {
  enum Kind : uint8_t { kRegister, kVector, kMemory, kImmediate, kFlag };
  Kind kind = kRegister;
  clang::Expr *expr = nullptr;
  uint64_t size = 0;
  // The name of the 64-bit register, or empty if the compiler selects one.
  std::string reg;
  // The register that asm! gets the operand in, which is another one if it is
  // rbx: Rust doesn't let programs name that, as LLVM may reserve it.
  std::string holder;
  // Of an operand of asm!, that of the template.
  std::string name;
  std::string immediate;
  // Of an input, the output that has the same register.
  std::optional<unsigned> tied;
  bool is_output = false;
  bool is_read = false;
  // An output that may share its register with an input.
  bool is_late = false;
  // Whether the instructions use the second byte of the register.
  bool has_high_byte = false;
};

std::string GetRegisterOfConstraint(char c) {
  switch (c) {
  case 'a':
    return "rax";
  case 'b':
    return "rbx";
  case 'c':
    return "rcx";
  case 'd':
    return "rdx";
  case 'S':
    return "rsi";
  case 'D':
    return "rdi";
  default:
    return "";
  }
}

// The 64-bit register that a register with any size is a part of, or empty.
std::string GetWholeRegister(llvm::StringRef name) {
  name.consume_front("%");
  return llvm::StringSwitch<std::string>(name)
      .Cases({"rax", "eax", "ax", "al", "ah"}, "rax")
      .Cases({"rbx", "ebx", "bx", "bl", "bh"}, "rbx")
      .Cases({"rcx", "ecx", "cx", "cl", "ch"}, "rcx")
      .Cases({"rdx", "edx", "dx", "dl", "dh"}, "rdx")
      .Cases({"rsi", "esi", "si", "sil"}, "rsi")
      .Cases({"rdi", "edi", "di", "dil"}, "rdi")
      .Cases({"r8", "r8d", "r8w", "r8b"}, "r8")
      .Cases({"r9", "r9d", "r9w", "r9b"}, "r9")
      .Cases({"r10", "r10d", "r10w", "r10b"}, "r10")
      .Cases({"r11", "r11d", "r11w", "r11b"}, "r11")
      .Cases({"r12", "r12d", "r12w", "r12b"}, "r12")
      .Cases({"r13", "r13d", "r13w", "r13b"}, "r13")
      .Cases({"r14", "r14d", "r14w", "r14b"}, "r14")
      .Cases({"r15", "r15d", "r15w", "r15b"}, "r15")
      .Default("");
}

// The modifier of Rust for the part of a register with a size in bytes.
char GetSizeModifier(uint64_t size) {
  return size == 1 ? 'l' : size == 2 ? 'x' : size == 4 ? 'e' : 'r';
}

// The part of a 64-bit register that a modifier of Rust selects.
std::string GetPartOfRegister(const std::string &reg, char modifier) {
  if (modifier == 'r') {
    return reg;
  }
  if (llvm::isDigit(reg[1])) {
    return reg + (modifier == 'e' ? "d" : modifier == 'x' ? "w" : "b");
  }
  auto name = reg.substr(1);
  if (modifier == 'e') {
    return "e" + name;
  }
  if (modifier == 'x') {
    return name;
  }
  if (name.back() == 'x') {
    name.pop_back();
  }
  return name + (modifier == 'h' ? "h" : "l");
}

// The text of a piece of the string of an asm statement, which clang gives in
// the syntax of LLVM, for asm!.
std::string EscapeAsmText(llvm::StringRef text, bool is_llvm) {
  std::string out;
  bool skips = false;
  for (size_t i = 0; i < text.size(); ++i) {
    char c = text[i];
    if (is_llvm && c == '$' && i + 1 < text.size()) {
      c = text[++i];
      // Of the alternatives for each dialect, the first is for AT&T's.
      if (c == '|' || c == ')') {
        skips = c == '|';
        continue;
      }
      if (c == '(') {
        continue;
      }
    }
    if (skips) {
      continue;
    }
    if (c == '{' || c == '}') {
      out += c;
    }
    out += c;
  }
  return out;
}

// Whether an operand with a constraint can be an immediate with a value.
bool AcceptsImmediate(llvm::StringRef letters, const llvm::APSInt &value) {
  auto is_unsigned = [&](unsigned bits) {
    return !value.isNegative() && value.getActiveBits() <= bits;
  };
  return llvm::any_of(letters, [&](char c) {
    switch (c) {
    case 'i':
    case 'n':
    case 'g':
      return true;
    case 'I':
      return is_unsigned(5);
    case 'J':
      return is_unsigned(6);
    case 'K':
      return value.isSignedIntN(8);
    case 'M':
      return is_unsigned(2);
    case 'N':
      return is_unsigned(8);
    case 'O':
      return is_unsigned(7);
    case 'e':
      return value.isSignedIntN(32);
    case 'Z':
      return is_unsigned(32);
    default:
      return false;
    }
  });
}

// Whether assembly defines a symbol.
bool HasLabel(llvm::StringRef text, llvm::StringRef symbol) {
  for (size_t i = text.find(symbol); i != llvm::StringRef::npos;
       i = text.find(symbol, i + 1)) {
    if ((i == 0 || llvm::isSpace(text[i - 1]) || text[i - 1] == ';') &&
        text.substr(i + symbol.size()).starts_with(":")) {
      return true;
    }
  }
  return false;
}

void CollectFunctions(clang::DeclContext *context,
                      std::vector<clang::FunctionDecl *> &functions) {
  for (auto *decl : context->decls()) {
    if (auto *function = clang::dyn_cast<clang::FunctionDecl>(decl)) {
      functions.push_back(function);
    } else if (clang::isa<clang::LinkageSpecDecl, clang::NamespaceDecl>(decl)) {
      CollectFunctions(clang::cast<clang::DeclContext>(decl), functions);
    }
  }
}

// The registers that an instruction uses without naming them, if it is known to
// access no other memory than its operands.
std::optional<std::vector<std::string>>
GetImplicitRegisters(llvm::StringRef name, size_t num_args) {
  using Registers = std::vector<std::string>;
  if (name == "cpuid") {
    return Registers{"rax", "rbx", "rcx", "rdx"};
  }
  if (name == "xgetbv" || name == "rdtscp") {
    return Registers{"rax", "rcx", "rdx"};
  }
  if (llvm::is_contained({"rdtsc", "cltd", "cqto", "cwtd", "cdq", "cqo"},
                         name)) {
    return Registers{"rax", "rdx"};
  }
  if (llvm::is_contained(
          {"cltq", "cwtl", "cbtw", "cwde", "cdqe", "lahf", "sahf"}, name)) {
    return Registers{"rax"};
  }
  static const llvm::StringSet<> others = {
      "nop",       "pause",     "lfence",    "mfence",    "sfence",
      "clc",       "stc",       "cmc",       "ud2",       "int3",
      "endbr64",   "emms",      "sqrtss",    "sqrtsd",    "addss",
      "addsd",     "subss",     "subsd",     "mulss",     "mulsd",
      "divss",     "divsd",     "minss",     "minsd",     "maxss",
      "maxsd",     "roundss",   "roundsd",   "ucomiss",   "ucomisd",
      "comiss",    "comisd",    "cvtss2sd",  "cvtsd2ss",  "cvtsi2ss",
      "cvtsi2sd",  "movss",     "movsd",     "movd",      "movaps",
      "movapd",    "xorps",     "xorpd",     "andps",     "andpd",
      "orps",      "orpd",      "stmxcsr",   "fnstcw",    "fnstsw",
      "cvtsi2sdl", "cvtsi2sdq", "cvtsi2ssl", "cvtsi2ssq", "cvttsd2si",
      "cvttss2si", "cvtsd2si",  "cvtss2si",  "rdrand",    "rdseed"};
  static const llvm::StringSet<> with_suffix = {
      "mov",    "movabs", "xchg",  "xadd",  "bswap",  "add",  "adc",   "sub",
      "sbb",    "cmp",    "test",  "and",   "or",     "xor",  "not",   "neg",
      "inc",    "dec",    "shl",   "sal",   "shr",    "sar",  "shld",  "shrd",
      "rol",    "ror",    "rcl",   "rcr",   "bt",     "btc",  "btr",   "bts",
      "bsf",    "bsr",    "lzcnt", "tzcnt", "popcnt", "andn", "bextr", "blsi",
      "blsmsk", "blsr",   "bzhi",  "pdep",  "pext",   "rorx", "sarx",  "shlx",
      "shrx",   "adcx",   "adox",  "crc32", "lea"};
  static const llvm::StringSet<> conditions = {
      "a",  "ae",  "b",  "be",  "c",  "e",  "g",  "ge",  "l",  "le",
      "na", "nae", "nb", "nbe", "nc", "ne", "ng", "nge", "nl", "nle",
      "no", "np",  "ns", "nz",  "o",  "p",  "pe", "po",  "s",  "z"};
  auto is_one_of = [&](const llvm::StringSet<> &names, llvm::StringRef word) {
    return names.contains(word) ||
           (!word.empty() && llvm::StringRef("bwlq").contains(word.back()) &&
            names.contains(word.drop_back()));
  };
  if (others.contains(name) || is_one_of(with_suffix, name) ||
      (name.starts_with("set") && conditions.contains(name.substr(3))) ||
      (name.starts_with("cmov") && is_one_of(conditions, name.substr(4)))) {
    return Registers{};
  }
  // movzbl, movslq, ...
  if ((name.starts_with("movz") || name.starts_with("movs")) &&
      name.size() == 6 &&
      name.find_first_not_of("bwlq", 4) == llvm::StringRef::npos) {
    return Registers{};
  }
  for (const char *base : {"cmpxchg", "mul", "imul", "div", "idiv", "mulx"}) {
    auto rest = name;
    if (!rest.consume_front(base) || rest.size() > 1 ||
        (rest.size() == 1 && !llvm::StringRef("bwlq").contains(rest[0]))) {
      continue;
    }
    if (llvm::StringRef(base) == "cmpxchg") {
      return Registers{"rax"};
    }
    if (llvm::StringRef(base) == "mulx") {
      return Registers{"rdx"};
    }
    return num_args == 1 ? Registers{"rax", "rdx"} : Registers{};
  }
  return std::nullopt;
}

// Whether the first instruction moves the value of rbx to a register and the
// last one moves it back, as around cpuid in code for old compilers, which
// don't let programs use rbx. The others may not use the register.
bool SavesRbx(llvm::ArrayRef<llvm::StringRef> lines) {
  if (lines.size() < 3) {
    return false;
  }
  auto get_saved = [](llvm::StringRef line, bool is_first) -> std::string {
    auto name = line.take_until(llvm::isSpace);
    auto [from, to] = line.drop_front(name.size()).split(',');
    bool is_exchange = name == "xchg" || name == "xchgq";
    if (!is_exchange && (!is_first || (name != "mov" && name != "movq"))) {
      return "";
    }
    from = from.trim();
    to = to.trim();
    if (is_exchange && to == "%rbx") {
      std::swap(from, to);
    }
    return from == "%rbx" && to.starts_with("%") && to != "%rbx" ? to.str()
                                                                 : "";
  };
  auto saved = get_saved(lines.front(), true);
  return !saved.empty() && saved == get_saved(lines.back(), false) &&
         llvm::none_of(lines.drop_front().drop_back(), [&](auto line) {
           return line.contains(saved) || line.starts_with("j");
         });
}

// Whether instructions access no other memory than their operands, and change
// no other registers than those that the statement declares. In the text, an
// operand is % and its number if it is in a register, and @ if it is in memory.
bool IsSafeAssembly(llvm::StringRef text, std::vector<std::string> declared) {
  // The registers whose values the stack has can change until then.
  std::vector<std::string> pushed;
  bool jumps = false;
  bool pushes = false;
  auto can_change = [&](const std::string &reg) {
    return llvm::is_contained(declared, reg) || llvm::is_contained(pushed, reg);
  };
  llvm::SmallVector<llvm::StringRef> parts;
  llvm::SplitString(text, parts, "\n;");
  llvm::SmallVector<llvm::StringRef> lines;
  for (auto line : parts) {
    line = line.split('#').first.trim();
    // Local labels.
    while (!line.empty() && llvm::isDigit(line[0])) {
      line = line.ltrim("0123456789");
      if (!line.consume_front(":")) {
        return false;
      }
      line = line.ltrim();
    }
    if (!line.empty()) {
      lines.push_back(line);
    }
  }
  if (SavesRbx(lines)) {
    lines.pop_back();
    lines.erase(lines.begin());
    declared.emplace_back("rbx");
  }
  for (auto line : lines) {
    if (line.consume_front("lock")) {
      line = line.ltrim();
    }
    // That of a pause.
    if (line.consume_front("rep") && !line.empty() && line.trim() != "nop") {
      return false;
    }
    if (line.empty()) {
      continue;
    }
    line = line.ltrim();
    auto name = line.take_until(llvm::isSpace);
    auto rest = line.drop_front(name.size()).trim();
    // Padding.
    if (name == ".align" || name == ".balign" || name == ".p2align") {
      continue;
    }
    llvm::SmallVector<llvm::StringRef> args;
    if (!rest.empty()) {
      rest.split(args, ',');
    }
    if (name.starts_with("j")) {
      auto label = rest.rtrim("bf");
      if (label.size() + 1 != rest.size() || label.empty() ||
          !llvm::all_of(label, llvm::isDigit)) {
        return false;
      }
      jumps = true;
      continue;
    }
    if (name == "push" || name == "pushq" || name == "pop" || name == "popq") {
      if (args.size() != 1 || !rest.consume_front("%")) {
        return false;
      }
      auto reg = GetWholeRegister(rest);
      if (name.starts_with("push")) {
        if (reg.empty()) {
          return false;
        }
        pushed.push_back(reg);
      } else {
        if (pushed.empty() || pushed.back() != reg) {
          return false;
        }
        pushed.pop_back();
      }
      pushes = true;
      continue;
    }
    auto implicit = GetImplicitRegisters(name, args.size());
    if (!implicit || !llvm::all_of(*implicit, can_change)) {
      return false;
    }
    bool is_lea = name.starts_with("lea");
    bool in_memory = false;
    bool in_register = false;
    for (auto arg : args) {
      arg = arg.trim();
      if (is_lea) {
        // It only computes the address.
        auto base = arg.find('%');
        arg = base == llvm::StringRef::npos ? arg.trim("()0123456789- \t")
                                            : arg.substr(base).rtrim(") \t");
        if (arg.empty()) {
          continue;
        }
      }
      if (arg == "@") {
        in_memory = true;
        continue;
      }
      if (arg.consume_front("$")) {
        if (arg.empty() || !llvm::all_of(arg, [](char c) {
              return llvm::isHexDigit(c) || c == 'x' || c == '-' || c == '+';
            })) {
          return false;
        }
        continue;
      }
      in_register = true;
      if (!arg.consume_front("%")) {
        return false;
      }
      if (!arg.empty() && llvm::isDigit(arg[0])) {
        continue;
      }
      auto reg = GetWholeRegister(arg);
      if (!can_change(reg.empty() ? arg.str() : reg)) {
        return false;
      }
    }
    // The index of the bit may be one of another object.
    if (in_memory && in_register && name.starts_with("bt")) {
      return false;
    }
  }
  return pushed.empty() && !(jumps && pushes);
}

std::string QuoteAsm(llvm::StringRef text) {
  std::string out = "\"";
  for (char c : text) {
    switch (c) {
    case '\n':
      out += "\\n";
      break;
    case '\t':
      out += "\\t";
      break;
    case '\r':
      break;
    case '"':
    case '\\':
      out += '\\';
      [[fallthrough]];
    default:
      out += c;
    }
  }
  return out + '"';
}
} // namespace

bool Converter::VisitGCCAsmStmt(clang::GCCAsmStmt *stmt) {
  // Without instructions, it only prevents optimizations.
  if (llvm::StringRef(stmt->getAsmString()).trim().empty() &&
      stmt->getNumOutputs() == stmt->getNumPlusOperands()) {
    StrCat("::libcc2rs::atomic_fence()", token::kSemiColon);
    return false;
  }
  curr_loc_ = stmt->getBeginLoc();
  if (ctx_.getTargetInfo().getTriple().getArch() != llvm::Triple::x86_64) {
    ReportUnsupported("inline assembly");
  }
  if (stmt->isAsmGoto()) {
    ReportUnsupported("inline assembly that jumps to a label");
  }
  ConvertAssembly(stmt);
  return false;
}

bool Converter::VisitFileScopeAsmDecl(clang::FileScopeAsmDecl *decl) {
  curr_loc_ = decl->getBeginLoc();
  if (!SupportsAnyAssembly() ||
      ctx_.getTargetInfo().getTriple().getArch() != llvm::Triple::x86_64) {
    ReportUnsupported("inline assembly");
  }
  auto text = decl->getAsmString();
  StrCat(std::format("::core::arch::global_asm!({}, options(att_syntax));",
                     QuoteAsm(EscapeAsmText(text, false))));
  std::vector<clang::FunctionDecl *> functions;
  CollectFunctions(ctx_.getTranslationUnitDecl(), functions);
  clang::ASTNameGenerator names(ctx_);
  for (auto *function : functions) {
    if (function->isCanonicalDecl() && !function->isDefined() &&
        !function->isTemplated() && HasLabel(text, names.getName(function))) {
      ConvertAssemblyFunction(function, names.getName(function));
    }
  }
  return false;
}

// A function that calls the one that assembly defines.
void Converter::ConvertAssemblyFunction(clang::FunctionDecl *decl,
                                        const std::string &symbol) {
  curr_loc_ = decl->getBeginLoc();
  NoteDefinition(GetNamedDeclAsString(decl));
  auto convert = [&](clang::QualType type) {
    if (type->isVoidType()) {
      return std::string("()");
    }
    if (!type->isIntegralOrEnumerationType() && !type->isObjectPointerType() &&
        !type->isVoidPointerType() && !type->isRealFloatingType()) {
      ReportUnsupported(llvm::Twine("the type '") + type.getAsString() +
                        "' in a function that assembly defines");
    }
    return ToString(type);
  };
  if (decl->isVariadic()) {
    ReportUnsupported("a variadic function that assembly defines");
  }
  std::string params;
  std::string args;
  for (unsigned i = 0; i < decl->getNumParams(); ++i) {
    params +=
        std::format("a{}: {}, ", i, convert(decl->getParamDecl(i)->getType()));
    args += std::format("a{}, ", i);
  }
  auto signature =
      std::format("({}) -> {}", params, convert(decl->getReturnType()));
  StrCat(std::format("pub unsafe fn {}{} {{ unsafe extern \"C\" {{ "
                     "#[link_name = \"{}\"] fn __function{}; }} "
                     "__function({}) }}",
                     GetNamedDeclAsString(decl), signature, symbol, signature,
                     args));
}

void Converter::ConvertAssembly(clang::GCCAsmStmt *stmt) {
  std::vector<AsmOperand> operands;
  auto parse = [&](const std::string &constraint, clang::Expr *expr,
                   bool is_output) {
    AsmOperand operand;
    operand.expr = expr;
    operand.is_output = is_output;
    operand.is_read = !is_output || constraint.starts_with("+");
    operand.is_late = is_output && !llvm::StringRef(constraint).contains('&');
    operand.size = ctx_.getTypeSizeInChars(expr->getType()).getQuantity();
    operand.name =
        std::format("__{}{}", is_output ? "out" : "in", operands.size());
    llvm::StringRef letters = constraint;
    if (letters.consume_front("=@cc")) {
      operand.kind = AsmOperand::kFlag;
      operand.immediate = letters;
      return operand;
    }
    letters = letters.ltrim("=+&%");
    if (unsigned index = 0; !letters.empty() && llvm::isDigit(letters[0]) &&
                            !letters.consumeInteger(10, index)) {
      operand.tied = index;
      operand.kind = operands[index].kind;
      operand.reg = operands[index].reg;
      operand.name = operands[index].name;
      return operand;
    }
    clang::Expr::EvalResult value;
    if (!is_output && expr->EvaluateAsInt(value, ctx_) &&
        AcceptsImmediate(letters, value.Val.getInt())) {
      operand.kind = AsmOperand::kImmediate;
      operand.immediate = llvm::toString(value.Val.getInt(), 10);
      return operand;
    }
    if (auto *ref =
            clang::dyn_cast<clang::DeclRefExpr>(expr->IgnoreParenImpCasts())) {
      // register long x asm("r10");
      auto *var = clang::dyn_cast<clang::VarDecl>(ref->getDecl());
      auto *label = var && var->getStorageClass() == clang::SC_Register
                        ? var->getAttr<clang::AsmLabelAttr>()
                        : nullptr;
      if (label && letters.contains('r')) {
        operand.reg = GetWholeRegister(label->getLabel());
        if (operand.reg.empty()) {
          ReportUnsupported("this register of inline assembly");
        }
        return operand;
      }
    }
    operand.has_high_byte = letters.contains('Q');
    if (letters.find_first_of("rqQRlg") != llvm::StringRef::npos) {
      return operand;
    }
    for (char c : letters) {
      if (operand.reg = GetRegisterOfConstraint(c); !operand.reg.empty()) {
        return operand;
      }
    }
    if (letters.find_first_of("xv") != llvm::StringRef::npos &&
        expr->getType()->isRealFloatingType() && operand.size <= 8) {
      operand.kind = AsmOperand::kVector;
      return operand;
    }
    if (letters.find_first_of("mo") != llvm::StringRef::npos) {
      operand.kind = AsmOperand::kMemory;
      return operand;
    }
    ReportUnsupported(llvm::Twine("the constraint '") + constraint +
                      "' of inline assembly");
  };
  for (unsigned i = 0; i < stmt->getNumOutputs(); ++i) {
    operands.push_back(
        parse(stmt->getOutputConstraint(i), stmt->getOutputExpr(i), true));
  }
  for (unsigned i = 0; i < stmt->getNumInputs(); ++i) {
    operands.push_back(
        parse(stmt->getInputConstraint(i), stmt->getInputExpr(i), false));
  }

  std::vector<std::string> clobbers;
  for (unsigned i = 0; i < stmt->getNumClobbers(); ++i) {
    auto name = stmt->getClobber(i);
    auto clobber = llvm::StringRef(name).ltrim('%');
    if (clobber == "memory" || clobber == "cc" || clobber == "flags" ||
        clobber == "dirflag" || clobber == "fpsr" || clobber == "redzone") {
      continue;
    }
    if (auto reg = GetWholeRegister(clobber); !reg.empty()) {
      clobbers.push_back(reg);
    } else if (clobber.consume_front("xmm") || clobber.consume_front("ymm")) {
      clobbers.push_back("xmm" + clobber.str());
    } else {
      ReportUnsupported(llvm::Twine("the clobber '") + name +
                        "' of inline assembly");
    }
  }

  // The value that a register has first may be that of another operand.
  for (auto &input : operands) {
    if (input.is_output || input.tied || input.reg.empty()) {
      continue;
    }
    for (unsigned i = 0; i < stmt->getNumOutputs(); ++i) {
      if (operands[i].reg == input.reg && !operands[i].is_read) {
        input.tied = i;
        input.name = operands[i].name;
      }
    }
  }

  // While rbx has another value, no operand may be in it, which is only certain
  // if all have explicit registers.
  bool uses_rbx =
      llvm::is_contained(clobbers, "rbx") ||
      llvm::any_of(operands, [](const auto &op) { return op.reg == "rbx"; });
  auto select_register = [&] {
    for (const char *reg : {"rcx", "rdx", "rax", "rsi", "rdi", "r8", "r9",
                            "r10", "r11", "r12", "r13", "r14", "r15"}) {
      if (!llvm::is_contained(clobbers, reg) &&
          llvm::none_of(operands, [&](const auto &operand) {
            return operand.reg == reg || operand.holder == reg;
          })) {
        return std::string(reg);
      }
    }
    ReportUnsupported("inline assembly with so many operands");
  };
  for (auto &operand : operands) {
    if (operand.kind == AsmOperand::kImmediate ||
        operand.kind == AsmOperand::kVector || operand.tied) {
      continue;
    }
    operand.holder = operand.reg;
    if (operand.reg == "rbx" || (uses_rbx && operand.reg.empty())) {
      operand.holder = select_register();
      operand.is_late = false;
    }
    if (operand.reg.empty()) {
      operand.reg = operand.holder;
    }
  }
  for (auto &operand : operands) {
    if (operand.tied) {
      operand.reg = operands[*operand.tied].reg;
    }
  }

  // General registers are passed as integers with the size of the largest
  // operand in them.
  auto get_width = [&](const AsmOperand &operand) {
    auto size = operand.size;
    for (unsigned i = 0; i < operands.size(); ++i) {
      if (operands[i].tied &&
          operands[*operands[i].tied].name == operand.name) {
        size = std::max(size, operands[i].size);
      }
    }
    return size <= 4 ? 4 : 8;
  };
  bool allows_any = SupportsAnyAssembly();
  // The instructions, with a mark in place of each operand.
  std::string skeleton;
  PushBrace block(*this);
  std::string prologue;
  std::string epilogue;
  std::string flags;
  std::string results;
  // The operands of asm!, of which the explicit registers have to be last.
  std::string named;
  std::string explicit_;
  auto pass = [&](const AsmOperand &operand, const std::string &direction,
                  const std::string &value, int width) {
    if (operand.holder.empty()) {
      named += std::format(", {} = {}({}) {}", operand.name, direction,
                           operand.kind == AsmOperand::kVector ? "xmm_reg"
                           : operand.has_high_byte             ? "reg_abcd"
                                                               : "reg",
                           value);
    } else {
      explicit_ += std::format(
          ", {}(\"{}\") {}", direction,
          GetPartOfRegister(operand.holder, width == 4 ? 'e' : 'r'), value);
    }
  };
  // The part of the register of an operand, in the text for asm!.
  auto get_register = [&](const AsmOperand &operand, char part) {
    return operand.reg.empty() ? std::format("{{{}:{}}}", operand.name, part)
                               : "%" + GetPartOfRegister(operand.reg, part);
  };
  auto check = [&](const AsmOperand &operand) {
    auto type = operand.expr->getType();
    bool is_pointer = type->isObjectPointerType() || type->isVoidPointerType();
    if ((!type->isIntegralOrEnumerationType() && !type->isRealFloatingType() &&
         (!is_pointer || !allows_any)) ||
        operand.size > 8 || operand.expr->refersToBitField()) {
      ReportUnsupported(llvm::Twine("an operand of type '") +
                        type.getAsString() + "' of inline assembly");
    }
  };
  auto to_bits = [&](const AsmOperand &operand, std::string value,
                     uint64_t width) {
    auto type = operand.expr->getType();
    if (type->isRealFloatingType()) {
      value = std::format("({}).to_bits()", value);
    } else if (type->isEnumeralType()) {
      value = std::format("(({}) as i32)", value);
    }
    return std::format("({}) as u{}", value, width);
  };
  auto from_bits = [&](const AsmOperand &operand, const std::string &value) {
    auto type = operand.expr->getType();
    if (type->isBooleanType()) {
      return std::format("{} as u8 != 0", value);
    }
    if (type->isRealFloatingType()) {
      return std::format("f{0}::from_bits({1} as u{0})", operand.size * 8,
                         value);
    }
    if (type->isEnumeralType()) {
      ReportUnsupported("an output of inline assembly with an enumeration");
    }
    return std::format("{} as {}", value, ToString(type));
  };
  auto read = [&](const AsmOperand &operand, int width) {
    check(operand);
    auto value = ConvertFreshRValue(operand.expr);
    return operand.kind == AsmOperand::kVector
               ? value
               : to_bits(operand, value, width * 8);
  };

  for (unsigned i = 0; i < operands.size(); ++i) {
    auto &operand = operands[i];
    if (operand.kind == AsmOperand::kImmediate || operand.tied) {
      continue;
    }
    auto place = std::format("__place{}", i);
    if (operand.kind == AsmOperand::kMemory && !allows_any) {
      // The instructions get a copy, which has space for 16 bytes, the most
      // that one of them accesses.
      check(operand);
      auto bits = operand.size * 8;
      std::string value = "0";
      if (operand.is_output) {
        StrCat(std::format("let {} = {};", place,
                           ConvertFreshPointer(operand.expr)));
        value = std::format("{}.read()", place);
        results +=
            std::format("{}.write({});", place,
                        from_bits(operand, std::format("({}_memory as u{})",
                                                       operand.name, bits)));
      } else {
        value = ConvertFreshRValue(operand.expr);
      }
      StrCat(std::format("let mut {}_memory = {} as u128;", operand.name,
                         to_bits(operand, value, bits)),
             std::format("let {0} = &raw mut {0}_memory;", operand.name));
      pass(operand, "in", operand.name, 8);
      continue;
    }
    if (operand.kind == AsmOperand::kMemory) {
      StrCat(std::format("let {} = &raw const *({});", operand.name,
                         ConvertFreshPointer(operand.expr)));
      pass(operand, "in", operand.name, 8);
      continue;
    }
    if (!operand.is_output) {
      continue;
    }
    check(operand);
    auto pointer = ConvertFreshPointer(operand.expr);
    auto value = operand.kind == AsmOperand::kVector
                     ? operand.name
                     : from_bits(operand, operand.name);
    if (allows_any) {
      StrCat(std::format("let {} = &raw mut *({});", place, pointer));
      results += std::format("*{} = {};", place, value);
    } else {
      StrCat(std::format("let {} = {};", place, pointer));
      results += std::format("{}.write({});", place, value);
    }
  }

  for (unsigned i = 0; i < operands.size(); ++i) {
    auto &operand = operands[i];
    if (operand.kind == AsmOperand::kImmediate ||
        operand.kind == AsmOperand::kMemory || operand.tied) {
      continue;
    }
    if (operand.kind == AsmOperand::kFlag) {
      StrCat(std::format("let {}: u32;", operand.name));
      pass(operand, "out", operand.name, 4);
      flags +=
          std::format("\nset{} {}\nmovzbl {}, {}", operand.immediate,
                      get_register(operand, 'l'), get_register(operand, 'l'),
                      get_register(operand, 'e'));
      continue;
    }
    bool is_vector = operand.kind == AsmOperand::kVector;
    int width = get_width(operand);
    // The value that the register has first.
    std::string input;
    if (operand.is_read) {
      input = read(operand, width);
    }
    for (auto &other : operands) {
      if (other.tied && operands[*other.tied].name == operand.name) {
        input = read(other, width);
      }
    }
    if (!input.empty()) {
      auto in = std::format("{}_value", operand.name);
      StrCat(std::format("let {} = {};", in, input));
      input = in;
    }
    if (operand.is_output) {
      StrCat(std::format("let {}: {};", operand.name,
                         is_vector ? ToString(operand.expr->getType())
                                   : std::format("u{}", width * 8)));
    }
    const char *late = operand.is_late ? "late" : "";
    if (!operand.is_output) {
      pass(operand, "in", input, width);
    } else if (input.empty()) {
      pass(operand, std::format("{}out", late), operand.name, width);
    } else {
      pass(operand, std::format("in{}out", late),
           std::format("{} => {}", input, operand.name), width);
    }
    if (operand.reg == "rbx") {
      // It has the value of the operand only during the instructions.
      prologue += std::format("xchgq %rbx, %{}\n", operand.holder);
      epilogue += std::format("\nxchgq %rbx, %{}", operand.holder);
    }
  }

  for (const auto &reg : clobbers) {
    if (reg == "rbx") {
      auto saved = select_register();
      explicit_ += std::format(", out(\"{}\") _", saved);
      prologue += std::format("movq %rbx, %{}\n", saved);
      epilogue += std::format("\nmovq %{}, %rbx", saved);
    } else {
      explicit_ += std::format(", out(\"{}\") _", reg);
    }
  }

  std::string text;
  if (stmt->isSimple()) {
    text = EscapeAsmText(stmt->getAsmString(), false);
    skeleton = text;
  } else {
    llvm::SmallVector<clang::GCCAsmStmt::AsmStringPiece> pieces;
    unsigned offset = 0;
    if (stmt->AnalyzeAsmString(pieces, ctx_, offset) != 0) {
      ReportUnsupported("this inline assembly");
    }
    for (const auto &piece : pieces) {
      if (piece.isString()) {
        if (llvm::StringRef(piece.getString()).contains("${:")) {
          ReportUnsupported("a unique label in inline assembly");
        }
        auto part = EscapeAsmText(piece.getString(), true);
        text += part;
        skeleton += part;
        continue;
      }
      auto number = piece.getOperandNo();
      // The inputs of those with a + are after the others.
      if (number >= operands.size()) {
        ReportUnsupported("this operand of inline assembly");
      }
      const auto &operand = operands[number];
      char modifier = piece.getModifier();
      if (operand.kind == AsmOperand::kImmediate) {
        auto value =
            (modifier == 'c' || modifier == 'P' ? "" : "$") + operand.immediate;
        text += value;
        skeleton += value;
        continue;
      }
      if (operand.kind == AsmOperand::kMemory) {
        if (modifier != '\0' && !llvm::StringRef("bwkqH").contains(modifier)) {
          ReportUnsupported("this operand of inline assembly");
        }
        skeleton += modifier == 'H' ? "8@" : "@";
        text += std::format("{}({})", modifier == 'H' ? "8" : "",
                            get_register(operand, 'r'));
        continue;
      }
      if (operand.kind == AsmOperand::kVector) {
        skeleton += std::format("%{}", operand.tied.value_or(number));
        text += std::format("{{{}}}", operand.name);
        continue;
      }
      char part = 0;
      switch (modifier) {
      case '\0':
        part = GetSizeModifier(operand.size);
        break;
      case 'b':
        part = 'l';
        break;
      case 'h':
        part = 'h';
        break;
      case 'w':
        part = 'x';
        break;
      case 'k':
        part = 'e';
        break;
      case 'q':
      case 'a':
        part = 'r';
        break;
      default:
        ReportUnsupported(llvm::Twine("the modifier '") +
                          llvm::Twine(modifier) + "' of inline assembly");
      }
      auto reg = get_register(operand, part);
      auto mark = std::format("%{}", operand.tied.value_or(number));
      skeleton += modifier == 'a' ? "(" + mark + ")" : mark;
      text += modifier == 'a' ? std::format("({})", reg) : reg;
    }
  }
  if (!allows_any) {
    auto declared = clobbers;
    for (const auto &operand : operands) {
      declared.push_back(operand.reg);
    }
    if (!IsSafeAssembly(skeleton, declared)) {
      ReportUnsupported("inline assembly that may access any memory");
    }
  }
  // asm! needs a use of each operand.
  for (const auto &operand : operands) {
    if (operand.kind != AsmOperand::kImmediate && operand.holder.empty() &&
        !operand.tied && !text.contains("{" + operand.name + ":") &&
        !text.contains("{" + operand.name + "}")) {
      text += std::format(" /* {{{}}} */", operand.name);
    }
  }
  StrCat(std::format("{}!({}{}{}, options(att_syntax));",
                     allows_any ? "::core::arch::asm" : "::libcc2rs::safe_asm",
                     QuoteAsm(prologue + text + flags + epilogue), named,
                     explicit_));
  StrCat(results);
}
} // namespace cpp2rust
