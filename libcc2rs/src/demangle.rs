// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The names of the Itanium C++ ABI, which abi::__cxa_demangle turns into the
// declarations that they stand for, written as libstdc++ does.

use std::rc::Rc;

type Name = Rc<Node>;

// The nesting of the names that are accepted.
const MAX_DEPTH: usize = 256;
// The length of a result: one that refers to itself many times grows
// exponentially.
const MAX_LENGTH: usize = 1 << 20;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct Qualifiers {
    is_const: bool,
    is_volatile: bool,
    is_restrict: bool,
}

impl Qualifiers {
    fn is_empty(self) -> bool {
        self == Self::default()
    }
}

enum Node {
    Text(String),
    // A name of std that is abbreviated, and the one of its constructors.
    Abbreviation(&'static str, &'static str),
    Scope(Name, Name),
    // A function, and what is local to it.
    Local(Name, Name),
    Template(Name, Vec<Name>),
    Tagged(Name, String),
    Parameter(usize),
    FunctionParameter(Option<usize>),
    Pack(Vec<Name>),
    Expansion(Name),
    PackLength(Name),
    Constructor(Name),
    Destructor(Name),
    Conversion(Name),
    LiteralOperator(String),
    Operator(&'static str),
    Lambda(Vec<Name>, usize),
    Unnamed(usize),
    Bindings(Vec<Name>),
    Qualified(Name, Qualifiers),
    Vendor(Name, Name),
    Pointer(Name),
    Reference(Name, bool),
    MemberPointer(Name, Name),
    Array(Option<Name>, Name),
    Function(FunctionType),
    Suffixed(Name, &'static str),
    Vector(Name, Name),
    // A function with its type.
    Encoding(Name, FunctionType),
    Prefixed(&'static str, Name),
    Between(&'static str, Name, &'static str, Name),
    Clone(Name, String),
    Literal(Name, String),
    Unary(&'static str, Name),
    Postfix(Name, &'static str),
    Binary(Name, &'static str, Name),
    Conditional(Name, Name, Name),
    Call(Name, Vec<Name>),
    Cast(Name, Vec<Name>),
    NamedCast(&'static str, Name, Name),
    Braces(Option<Name>, Vec<Name>),
    Enclosed(&'static str, Name, &'static str),
    New(Vec<Name>, Name, Option<Vec<Name>>),
    Fold(Option<Name>, &'static str, Option<Name>),
}

#[derive(Clone)]
struct FunctionType {
    result: Option<Name>,
    parameters: Vec<Name>,
    qualifiers: Qualifiers,
    reference: &'static str,
    exceptions: Option<Name>,
    is_transaction_safe: bool,
}

const OPERATORS: &[(&str, &str, u8)] = &[
    ("aN", "&=", 2),
    ("aS", "=", 2),
    ("aa", "&&", 2),
    ("ad", "&", 1),
    ("an", "&", 2),
    ("at", "alignof ", 1),
    ("aw", "co_await ", 1),
    ("az", "alignof ", 1),
    ("cl", "()", 2),
    ("cm", ",", 2),
    ("co", "~", 1),
    ("dV", "/=", 2),
    ("da", "delete[] ", 1),
    ("de", "*", 1),
    ("dl", "delete ", 1),
    ("ds", ".*", 2),
    ("dt", ".", 2),
    ("dv", "/", 2),
    ("eO", "^=", 2),
    ("eo", "^", 2),
    ("eq", "==", 2),
    ("ge", ">=", 2),
    ("gt", ">", 2),
    ("ix", "[]", 2),
    ("lS", "<<=", 2),
    ("le", "<=", 2),
    ("ls", "<<", 2),
    ("lt", "<", 2),
    ("mI", "-=", 2),
    ("mL", "*=", 2),
    ("mi", "-", 2),
    ("ml", "*", 2),
    ("mm", "--", 1),
    ("na", "new[]", 3),
    ("ne", "!=", 2),
    ("ng", "-", 1),
    ("nt", "!", 1),
    ("nw", "new", 3),
    ("oR", "|=", 2),
    ("oo", "||", 2),
    ("or", "|", 2),
    ("pL", "+=", 2),
    ("pl", "+", 2),
    ("pm", "->*", 2),
    ("pp", "++", 1),
    ("ps", "+", 1),
    ("pt", "->", 2),
    ("qu", "?", 3),
    ("rM", "%=", 2),
    ("rS", ">>=", 2),
    ("rm", "%", 2),
    ("rs", ">>", 2),
    ("ss", "<=>", 2),
    ("st", "sizeof ", 1),
    ("sz", "sizeof ", 1),
];

fn builtin_type(code: u8) -> Option<&'static str> {
    Some(match code {
        b'a' => "signed char",
        b'b' => "bool",
        b'c' => "char",
        b'd' => "double",
        b'e' => "long double",
        b'f' => "float",
        b'g' => "__float128",
        b'h' => "unsigned char",
        b'i' => "int",
        b'j' => "unsigned int",
        b'l' => "long",
        b'm' => "unsigned long",
        b'n' => "__int128",
        b'o' => "unsigned __int128",
        b's' => "short",
        b't' => "unsigned short",
        b'v' => "void",
        b'w' => "wchar_t",
        b'x' => "long long",
        b'y' => "unsigned long long",
        b'z' => "...",
        _ => return None,
    })
}

struct Parser<'a> {
    text: &'a [u8],
    position: usize,
    substitutions: Vec<Name>,
    depth: usize,
    is_conversion: bool,
}

fn text(text: &str) -> Name {
    Rc::new(Node::Text(text.to_string()))
}

impl Parser<'_> {
    fn peek(&self) -> u8 {
        self.peek_at(0)
    }

    fn peek_at(&self, offset: usize) -> u8 {
        self.text.get(self.position + offset).copied().unwrap_or(0)
    }

    fn accept(&mut self, token: &str) -> bool {
        let found = self.text[self.position..].starts_with(token.as_bytes());
        if found {
            self.position += token.len();
        }
        found
    }

    fn expect(&mut self, token: &str) -> Option<()> {
        self.accept(token).then_some(())
    }

    fn nested<T>(&mut self, parse: impl FnOnce(&mut Self) -> Option<T>) -> Option<T> {
        if self.depth == MAX_DEPTH {
            return None;
        }
        self.depth += 1;
        let result = parse(self);
        self.depth -= 1;
        result
    }

    fn add(&mut self, node: Name) -> Name {
        self.substitutions.push(node.clone());
        node
    }

    fn number(&mut self) -> Option<usize> {
        let start = self.position;
        let mut value = 0usize;
        while self.peek().is_ascii_digit() {
            value = value
                .checked_mul(10)?
                .checked_add((self.peek() - b'0') as usize)?;
            self.position += 1;
        }
        (self.position != start).then_some(value)
    }

    // An index that is omitted for the first one, and followed by '_'.
    fn index(&mut self) -> Option<usize> {
        if self.accept("_") {
            return Some(0);
        }
        let value = self.number()?;
        self.expect("_")?;
        value.checked_add(1)
    }

    fn base_36(&mut self) -> Option<usize> {
        let mut value = 0usize;
        loop {
            let digit = match self.peek() {
                c @ b'0'..=b'9' => c - b'0',
                c @ b'A'..=b'Z' => c - b'A' + 10,
                _ => break,
            };
            value = value.checked_mul(36)?.checked_add(digit as usize)?;
            self.position += 1;
        }
        self.expect("_")?;
        Some(value)
    }

    fn encoding(&mut self, is_outermost: bool) -> Option<Name> {
        self.nested(|this| this.encoding_at_depth(is_outermost))
    }

    fn encoding_at_depth(&mut self, is_outermost: bool) -> Option<Name> {
        if matches!(self.peek(), b'T' | b'G') {
            return self.special_name();
        }
        let (name, mut qualifiers) = self.name()?;
        if matches!(self.peek(), 0 | b'E') {
            return Some(name);
        }
        let result = if has_result(&name) {
            let result = self.ty()?;
            is_outermost.then_some(result)
        } else {
            None
        };
        let mut parameters = Vec::new();
        while !matches!(self.peek(), 0 | b'E' | b'.') {
            if self.peek() == b'Q' {
                break;
            }
            parameters.push(self.ty()?);
        }
        if parameters.is_empty() {
            return None;
        }
        qualifiers.result = result;
        qualifiers.parameters = parameters;
        Some(Rc::new(Node::Encoding(name, qualifiers)))
    }

    fn call_offset(&mut self) -> Option<()> {
        let skip_number = |this: &mut Self| {
            this.accept("n");
            this.number()
        };
        if self.accept("h") {
            skip_number(self)?;
            self.expect("_")
        } else {
            self.expect("v")?;
            skip_number(self)?;
            self.expect("_")?;
            skip_number(self)?;
            self.expect("_")
        }
    }

    fn special_name(&mut self) -> Option<Name> {
        const TYPES: &[(&str, &str)] = &[
            ("TV", "vtable for "),
            ("TT", "VTT for "),
            ("TI", "typeinfo for "),
            ("TS", "typeinfo name for "),
            ("TF", "typeinfo fn for "),
            ("TJ", "java Class for "),
        ];
        for (code, prefix) in TYPES {
            if self.accept(code) {
                return Some(Rc::new(Node::Prefixed(prefix, self.ty()?)));
            }
        }
        const NAMES: &[(&str, &str)] = &[
            ("TH", "TLS init function for "),
            ("TW", "TLS wrapper function for "),
            ("GV", "guard variable for "),
        ];
        for (code, prefix) in NAMES {
            if self.accept(code) {
                return Some(Rc::new(Node::Prefixed(prefix, self.name()?.0)));
            }
        }
        if self.accept("TA") {
            return Some(Rc::new(Node::Prefixed(
                "template parameter object for ",
                self.template_argument()?,
            )));
        }
        if self.accept("TC") {
            let derived = self.ty()?;
            self.number()?;
            self.expect("_")?;
            let base = self.ty()?;
            return Some(Rc::new(Node::Between(
                "construction vtable for ",
                base,
                "-in-",
                derived,
            )));
        }
        if self.accept("Tc") {
            self.call_offset()?;
            self.call_offset()?;
            return Some(Rc::new(Node::Prefixed(
                "covariant return thunk to ",
                self.encoding(true)?,
            )));
        }
        if matches!((self.peek(), self.peek_at(1)), (b'T', b'h' | b'v')) {
            self.position += 1;
            let prefix = if self.peek() == b'h' {
                "non-virtual thunk to "
            } else {
                "virtual thunk to "
            };
            self.call_offset()?;
            return Some(Rc::new(Node::Prefixed(prefix, self.encoding(true)?)));
        }
        if self.accept("GR") {
            let name = self.name()?.0;
            let index = if self.peek() == 0 || self.accept("_") {
                0
            } else {
                self.base_36()? + 1
            };
            return Some(Rc::new(Node::Between(
                "reference temporary #",
                text(&index.to_string()),
                " for ",
                name,
            )));
        }
        if self.accept("GTt") {
            return Some(Rc::new(Node::Prefixed(
                "transaction clone for ",
                self.encoding(true)?,
            )));
        }
        if self.accept("GTn") {
            return Some(Rc::new(Node::Prefixed(
                "non-transaction clone for ",
                self.encoding(true)?,
            )));
        }
        None
    }

    // A name, and the qualifiers of the member function it stands for.
    fn name(&mut self) -> Option<(Name, FunctionType)> {
        let mut member = FunctionType {
            result: None,
            parameters: Vec::new(),
            qualifiers: Qualifiers::default(),
            reference: "",
            exceptions: None,
            is_transaction_safe: false,
        };
        let name = match self.peek() {
            b'N' => self.nested_name(&mut member)?,
            b'Z' => self.local_name(&mut member)?,
            b'S' if self.peek_at(1) != b't' => {
                let name = self.substitution()?;
                if self.peek() != b'I' {
                    return Some((name, member));
                }
                self.template(name)?
            }
            _ => {
                let scope = self.accept("St").then(|| text("std"));
                let name = self.unqualified_name(None)?;
                let name = match scope {
                    Some(scope) => Rc::new(Node::Scope(scope, name)),
                    None => name,
                };
                if self.peek() == b'I' {
                    self.add(name.clone());
                    self.template(name)?
                } else {
                    name
                }
            }
        };
        Some((name, member))
    }

    fn template(&mut self, name: Name) -> Option<Name> {
        let arguments = self.template_arguments()?;
        Some(Rc::new(Node::Template(name, arguments)))
    }

    fn cv_qualifiers(&mut self) -> Qualifiers {
        Qualifiers {
            is_restrict: self.accept("r"),
            is_volatile: self.accept("V"),
            is_const: self.accept("K"),
        }
    }

    fn nested_name(&mut self, member: &mut FunctionType) -> Option<Name> {
        self.expect("N")?;
        // The one that has an explicit object parameter.
        self.accept("H");
        member.qualifiers = self.cv_qualifiers();
        member.reference = if self.accept("R") {
            "&"
        } else if self.accept("O") {
            "&&"
        } else {
            ""
        };
        let mut name: Option<Name> = None;
        while !self.accept("E") {
            let added = match self.peek() {
                b'S' if self.peek_at(1) != b't' => {
                    if name.is_some() {
                        return None;
                    }
                    name = Some(self.substitution()?);
                    continue;
                }
                b'S' => {
                    if name.is_some() {
                        return None;
                    }
                    self.position += 2;
                    name = Some(text("std"));
                    continue;
                }
                b'I' => self.template(name?)?,
                b'T' if name.is_none() => self.template_parameter()?,
                b'D' if name.is_none() && matches!(self.peek_at(1), b't' | b'T') => {
                    self.decltype()?
                }
                b'M' => {
                    // The initializer of a member, whose name is known.
                    self.position += 1;
                    continue;
                }
                0 => return None,
                _ => {
                    let member = self.unqualified_name(name.as_ref())?;
                    match name {
                        Some(scope) => Rc::new(Node::Scope(scope, member)),
                        None => member,
                    }
                }
            };
            if self.peek() != b'E' {
                self.add(added.clone());
            }
            name = Some(added);
        }
        name
    }

    fn discriminator(&mut self) -> Option<()> {
        if self.accept("__") {
            self.number()?;
            self.accept("_");
        } else if self.peek() == b'_' && self.peek_at(1).is_ascii_digit() {
            self.position += 2;
        }
        Some(())
    }

    fn local_name(&mut self, member: &mut FunctionType) -> Option<Name> {
        self.expect("Z")?;
        let function = self.encoding(false)?;
        self.expect("E")?;
        if self.accept("s") {
            self.discriminator()?;
            return Some(Rc::new(Node::Local(function, text("string literal"))));
        }
        let mut argument = None;
        if self.accept("d") {
            let index = if self.peek() == b'_' {
                1
            } else {
                self.number()? + 2
            };
            self.expect("_")?;
            argument = Some(text(&format!("{{default arg#{index}}}")));
        }
        let (mut entity, qualifiers) = self.name()?;
        *member = qualifiers;
        self.discriminator()?;
        if let Some(argument) = argument {
            entity = Rc::new(Node::Scope(argument, entity));
        }
        Some(Rc::new(Node::Local(function, entity)))
    }

    fn source_name(&mut self) -> Option<Name> {
        let length = self.number()?;
        let name = self
            .text
            .get(self.position..self.position.checked_add(length)?)?;
        if length == 0 {
            return None;
        }
        self.position += length;
        let name = String::from_utf8_lossy(name);
        if name.len() > 10
            && name.starts_with("_GLOBAL_")
            && matches!(name.as_bytes()[8], b'.' | b'_' | b'$')
            && name.as_bytes()[9] == b'N'
        {
            return Some(text("(anonymous namespace)"));
        }
        Some(text(&name))
    }

    fn unqualified_name(&mut self, scope: Option<&Name>) -> Option<Name> {
        let mut name = match self.peek() {
            b'0'..=b'9' => self.source_name()?,
            b'L' => {
                self.position += 1;
                let name = self.source_name()?;
                self.discriminator()?;
                name
            }
            b'F' => {
                self.position += 1;
                let name = self.unqualified_name(scope)?;
                Rc::new(Node::Suffixed(name, "[friend]"))
            }
            b'C' | b'D' if matches!(self.peek_at(1), b'0'..=b'9' | b'I') => {
                let is_constructor = self.peek() == b'C';
                self.position += 1;
                let is_inherited = is_constructor && self.accept("I");
                if !self.peek().is_ascii_digit() {
                    return None;
                }
                self.position += 1;
                if is_inherited {
                    self.ty()?;
                }
                let class = scope?.clone();
                Rc::new(if is_constructor {
                    Node::Constructor(class)
                } else {
                    Node::Destructor(class)
                })
            }
            b'D' if self.peek_at(1) == b'C' => {
                self.position += 2;
                let mut names = Vec::new();
                while !self.accept("E") {
                    names.push(self.source_name()?);
                }
                Rc::new(Node::Bindings(names))
            }
            b'U' => self.unnamed_type()?,
            b'a'..=b'z' => self.operator_name()?,
            _ => return None,
        };
        while self.accept("B") {
            let length = self.number()?;
            let tag = self
                .text
                .get(self.position..self.position.checked_add(length)?)?;
            self.position += length;
            name = Rc::new(Node::Tagged(name, String::from_utf8_lossy(tag).into()));
        }
        Some(name)
    }

    fn unnamed_type(&mut self) -> Option<Name> {
        if self.accept("Ut") {
            return Some(Rc::new(Node::Unnamed(self.index()? + 1)));
        }
        self.expect("Ul")?;
        let mut parameters = Vec::new();
        while !self.accept("E") {
            // The declarations of the template parameters aren't written.
            if self.peek() == b'T' && self.template_parameter_declaration()? {
                continue;
            }
            parameters.push(self.ty()?);
        }
        Some(Rc::new(Node::Lambda(parameters, self.index()? + 1)))
    }

    fn template_parameter_declaration(&mut self) -> Option<bool> {
        if self.accept("Ty") {
            return Some(true);
        }
        if self.accept("Tn") {
            self.ty()?;
            return Some(true);
        }
        if self.accept("Tt") {
            while !self.accept("E") {
                if !self.template_parameter_declaration()? {
                    return None;
                }
            }
            return Some(true);
        }
        if self.accept("Tp") {
            return self.template_parameter_declaration();
        }
        Some(false)
    }

    fn operator(&mut self) -> Option<(&'static str, &'static str, u8)> {
        let code = [self.peek(), self.peek_at(1)];
        let found = OPERATORS
            .iter()
            .find(|operator| operator.0.as_bytes() == code)?;
        self.position += 2;
        Some(*found)
    }

    fn operator_name(&mut self) -> Option<Name> {
        if self.accept("cv") {
            self.is_conversion = true;
            let ty = self.ty();
            self.is_conversion = false;
            return Some(Rc::new(Node::Conversion(ty?)));
        }
        if self.accept("li") {
            let length = self.number()?;
            let suffix = self
                .text
                .get(self.position..self.position.checked_add(length)?)?;
            self.position += length;
            return Some(Rc::new(Node::LiteralOperator(
                String::from_utf8_lossy(suffix).into(),
            )));
        }
        let (_, symbol, _) = self.operator()?;
        Some(Rc::new(Node::Operator(symbol)))
    }

    fn substitution(&mut self) -> Option<Name> {
        self.expect("S")?;
        if self.accept("_") {
            return self.substitutions.first().cloned();
        }
        if matches!(self.peek(), b'0'..=b'9' | b'A'..=b'Z') {
            let index = self.base_36()?.checked_add(1)?;
            return self.substitutions.get(index).cloned();
        }
        let (name, constructor) = match self.peek() {
            b'a' => ("std::allocator", "allocator"),
            b'b' => ("std::basic_string", "basic_string"),
            b's' => ("std::string", "basic_string"),
            b'i' => ("std::istream", "basic_istream"),
            b'o' => ("std::ostream", "basic_ostream"),
            b'd' => ("std::iostream", "basic_iostream"),
            _ => return None,
        };
        self.position += 1;
        // The whole name is written for its members that have its name.
        let mut node = Rc::new(Node::Abbreviation(name, constructor));
        if matches!(self.peek(), b'C' | b'D') {
            let expanded = match name {
                "std::string" => {
                    "std::basic_string<char, std::char_traits<char>, std::allocator<char> >"
                }
                "std::istream" => "std::basic_istream<char, std::char_traits<char> >",
                "std::ostream" => "std::basic_ostream<char, std::char_traits<char> >",
                "std::iostream" => "std::basic_iostream<char, std::char_traits<char> >",
                _ => name,
            };
            node = Rc::new(Node::Abbreviation(expanded, constructor));
        }
        if self.peek() == b'B' {
            self.position += 1;
            let length = self.number()?;
            let tag = self
                .text
                .get(self.position..self.position.checked_add(length)?)?;
            self.position += length;
            let tagged = Rc::new(Node::Tagged(node, String::from_utf8_lossy(tag).into()));
            return Some(self.add(tagged));
        }
        Some(node)
    }

    fn template_parameter(&mut self) -> Option<Name> {
        self.expect("T")?;
        if self.accept("L") {
            self.number()?;
            self.expect("_")?;
        }
        Some(Rc::new(Node::Parameter(self.index()?)))
    }

    fn template_arguments(&mut self) -> Option<Vec<Name>> {
        if !self.accept("I") {
            self.expect("J")?;
        }
        let mut arguments = Vec::new();
        while !self.accept("E") {
            arguments.push(self.template_argument()?);
        }
        Some(arguments)
    }

    fn template_argument(&mut self) -> Option<Name> {
        self.nested(|this| match this.peek() {
            b'L' => this.literal(),
            b'X' => {
                this.position += 1;
                let expression = this.expression()?;
                this.expect("E")?;
                Some(expression)
            }
            b'I' | b'J' => Some(Rc::new(Node::Pack(this.template_arguments()?))),
            b'T' if this.template_parameter_declaration()? => this.template_argument(),
            _ => this.ty(),
        })
    }

    fn decltype(&mut self) -> Option<Name> {
        self.position += 2;
        let expression = self.expression()?;
        self.expect("E")?;
        Some(Rc::new(Node::Enclosed("decltype (", expression, ")")))
    }

    fn ty(&mut self) -> Option<Name> {
        self.nested(Self::type_at_depth)
    }

    fn type_at_depth(&mut self) -> Option<Name> {
        if matches!(self.peek(), b'r' | b'V' | b'K') {
            let qualifiers = self.cv_qualifiers();
            if self.is_function_type() {
                let function = self.function_type(qualifiers)?;
                return Some(self.add(function));
            }
            let ty = self.ty()?;
            return Some(self.add(Rc::new(Node::Qualified(ty, qualifiers))));
        }
        if self.is_function_type() {
            let function = self.function_type(Qualifiers::default())?;
            return Some(self.add(function));
        }
        if let Some(name) = builtin_type(self.peek()) {
            self.position += 1;
            return Some(text(name));
        }
        let node = match self.peek() {
            b'P' => {
                self.position += 1;
                Node::Pointer(self.ty()?)
            }
            b'R' => {
                self.position += 1;
                Node::Reference(self.ty()?, false)
            }
            b'O' => {
                self.position += 1;
                Node::Reference(self.ty()?, true)
            }
            b'C' => {
                self.position += 1;
                Node::Suffixed(self.ty()?, " _Complex")
            }
            b'G' => {
                self.position += 1;
                Node::Suffixed(self.ty()?, " _Imaginary")
            }
            b'u' => {
                self.position += 1;
                return self.source_name();
            }
            b'U' if !matches!(self.peek_at(1), b'l' | b't') => {
                self.position += 1;
                let mut name = self.source_name()?;
                if self.peek() == b'I' {
                    name = self.template(name)?;
                }
                Node::Vendor(self.ty()?, name)
            }
            b'M' => {
                self.position += 1;
                let class = self.ty()?;
                Node::MemberPointer(class, self.ty()?)
            }
            b'A' => {
                self.position += 1;
                let size = if self.peek() == b'_' {
                    None
                } else if self.peek().is_ascii_digit() {
                    Some(text(&self.number()?.to_string()))
                } else {
                    Some(self.expression()?)
                };
                self.expect("_")?;
                Node::Array(size, self.ty()?)
            }
            b'T' => {
                if self.accept("Ts") || self.accept("Tu") || self.accept("Te") {
                    return Some(self.name()?.0);
                }
                let parameter = self.template_parameter()?;
                if self.peek() != b'I' {
                    return Some(self.add(parameter));
                }
                // The type of a conversion may be followed by the arguments of
                // the conversion.
                let start = (self.position, self.substitutions.len());
                let is_conversion = std::mem::take(&mut self.is_conversion);
                self.add(parameter.clone());
                let arguments = self.template_arguments();
                if is_conversion && (arguments.is_none() || self.peek() != b'I') {
                    self.position = start.0;
                    self.substitutions.truncate(start.1);
                    return Some(self.add(parameter));
                }
                Node::Template(parameter, arguments?)
            }
            b'S' if self.peek_at(1) != b't' => {
                let name = self.substitution()?;
                if self.peek() != b'I' {
                    return Some(name);
                }
                let arguments = self.template_arguments()?;
                Node::Template(name, arguments)
            }
            b'D' => return self.other_type(),
            _ => {
                let name = self.name()?.0;
                return Some(self.add(name));
            }
        };
        Some(self.add(Rc::new(node)))
    }

    fn other_type(&mut self) -> Option<Name> {
        let name = match self.peek_at(1) {
            b'a' => "auto",
            b'c' => "decltype(auto)",
            b'n' => "decltype(nullptr)",
            b'd' => "decimal64",
            b'e' => "decimal128",
            b'f' => "decimal32",
            b'h' => "half",
            b's' => "char16_t",
            b'i' => "char32_t",
            b'u' => "char8_t",
            b't' | b'T' => {
                let decltype = self.decltype()?;
                return Some(self.add(decltype));
            }
            b'p' => {
                self.position += 2;
                let pattern = self.ty()?;
                return Some(self.add(Rc::new(Node::Expansion(pattern))));
            }
            b'v' => {
                self.position += 2;
                let size = if self.accept("_") {
                    self.expression()?
                } else {
                    text(&self.number()?.to_string())
                };
                self.expect("_")?;
                let element = self.ty()?;
                return Some(self.add(Rc::new(Node::Vector(size, element))));
            }
            b'F' => {
                self.position += 2;
                let bits = self.number()?;
                if self.accept("x") {
                    return Some(text(&format!("_Float{bits}x")));
                }
                if self.accept("b") {
                    return Some(text("std::bfloat16_t"));
                }
                self.expect("_")?;
                return Some(text(&format!("_Float{bits}")));
            }
            b'B' | b'U' => {
                let is_unsigned = self.peek_at(1) == b'U';
                self.position += 2;
                let bits = if self.peek().is_ascii_digit() {
                    text(&self.number()?.to_string())
                } else {
                    self.expression()?
                };
                self.expect("_")?;
                return Some(Rc::new(Node::Enclosed(
                    if is_unsigned {
                        "unsigned _BitInt("
                    } else {
                        "signed _BitInt("
                    },
                    bits,
                    ")",
                )));
            }
            _ => return None,
        };
        self.position += 2;
        Some(text(name))
    }

    fn is_function_type(&self) -> bool {
        self.peek() == b'F'
            || (self.peek() == b'D' && matches!(self.peek_at(1), b'o' | b'O' | b'w' | b'x'))
    }

    fn function_type(&mut self, qualifiers: Qualifiers) -> Option<Name> {
        let is_transaction_safe = self.accept("Dx");
        let exceptions = if self.accept("Do") {
            Some(text(" noexcept"))
        } else if self.accept("DO") {
            let expression = self.expression()?;
            self.expect("E")?;
            Some(Rc::new(Node::Enclosed(" noexcept(", expression, ")")))
        } else if self.accept("Dw") {
            let mut types = Vec::new();
            while !self.accept("E") {
                types.push(self.ty()?);
            }
            Some(Rc::new(Node::Enclosed(
                " throw(",
                Rc::new(Node::Pack(types)),
                ")",
            )))
        } else {
            None
        };
        self.expect("F")?;
        self.accept("Y");
        let result = self.ty()?;
        let mut parameters = Vec::new();
        let mut reference = "";
        while !self.accept("E") {
            if self.accept("RE") {
                reference = "&";
                break;
            }
            if self.accept("OE") {
                reference = "&&";
                break;
            }
            parameters.push(self.ty()?);
        }
        if parameters.is_empty() {
            return None;
        }
        Some(Rc::new(Node::Function(FunctionType {
            result: Some(result),
            parameters,
            qualifiers,
            reference,
            exceptions,
            is_transaction_safe,
        })))
    }

    fn literal(&mut self) -> Option<Name> {
        self.expect("L")?;
        if self.accept("_Z") {
            let name = self.encoding(true)?;
            self.expect("E")?;
            return Some(name);
        }
        let ty = self.ty()?;
        let start = self.position;
        while self.peek() != b'E' {
            if self.peek() == 0 {
                return None;
            }
            self.position += 1;
        }
        let value = String::from_utf8_lossy(&self.text[start..self.position]).into_owned();
        self.position += 1;
        Some(Rc::new(Node::Literal(ty, value)))
    }

    fn expressions(&mut self, end: &str) -> Option<Vec<Name>> {
        let mut expressions = Vec::new();
        while !self.accept(end) {
            expressions.push(self.expression()?);
        }
        Some(expressions)
    }

    fn expression(&mut self) -> Option<Name> {
        self.nested(Self::expression_at_depth)
    }

    fn expression_at_depth(&mut self) -> Option<Name> {
        match self.peek() {
            b'L' => return self.literal(),
            b'T' => return self.template_parameter(),
            b'0'..=b'9' => return self.unresolved_name(),
            _ => {}
        }
        if self.accept("fp") {
            self.cv_qualifiers();
            return Some(Rc::new(if self.accept("T") {
                Node::FunctionParameter(None)
            } else {
                Node::FunctionParameter(Some(self.index()? + 1))
            }));
        }
        if self.accept("fL") {
            self.number()?;
            self.expect("p")?;
            self.cv_qualifiers();
            return Some(Rc::new(Node::FunctionParameter(Some(self.index()? + 1))));
        }
        if matches!(self.peek_at(1), b'l' | b'r' | b'L' | b'R') && self.peek() == b'f' {
            let kind = self.peek_at(1);
            self.position += 2;
            let (_, symbol, _) = self.operator()?;
            let first = self.expression()?;
            return Some(Rc::new(match kind {
                b'l' => Node::Fold(None, symbol, Some(first)),
                b'r' => Node::Fold(Some(first), symbol, None),
                _ => Node::Fold(Some(first), symbol, Some(self.expression()?)),
            }));
        }
        if self.accept("sr") {
            let scope = if self.peek().is_ascii_digit() {
                self.unresolved_scope()?
            } else {
                self.ty()?
            };
            self.accept("on");
            let member = self.unqualified_name(None)?;
            let name = Rc::new(Node::Scope(scope, member));
            if self.peek() == b'I' {
                return self.template(name);
            }
            return Some(name);
        }
        if self.accept("sp") {
            return Some(Rc::new(Node::Expansion(self.expression()?)));
        }
        if self.accept("sZ") {
            let pack = if self.peek() == b'T' {
                self.template_parameter()?
            } else {
                self.expression()?
            };
            return Some(Rc::new(Node::PackLength(pack)));
        }
        if self.accept("st") {
            return Some(Rc::new(Node::Enclosed("sizeof (", self.ty()?, ")")));
        }
        if self.accept("at") {
            return Some(Rc::new(Node::Enclosed("alignof (", self.ty()?, ")")));
        }
        if self.accept("ti") {
            return Some(Rc::new(Node::Enclosed("typeid (", self.ty()?, ")")));
        }
        if self.accept("te") {
            return Some(Rc::new(Node::Enclosed("typeid (", self.expression()?, ")")));
        }
        if self.accept("nx") {
            return Some(Rc::new(Node::Enclosed(
                "noexcept (",
                self.expression()?,
                ")",
            )));
        }
        if self.accept("tr") {
            return Some(text("throw"));
        }
        if self.accept("tw") {
            return Some(Rc::new(Node::Unary("throw ", self.expression()?)));
        }
        if self.accept("tl") {
            let ty = self.ty()?;
            return Some(Rc::new(Node::Braces(Some(ty), self.expressions("E")?)));
        }
        if self.accept("il") {
            return Some(Rc::new(Node::Braces(None, self.expressions("E")?)));
        }
        if self.accept("on") {
            return self.base_name();
        }
        if self.accept("cv") {
            let ty = self.ty()?;
            let values = if self.accept("_") {
                self.expressions("E")?
            } else {
                vec![self.expression()?]
            };
            return Some(Rc::new(Node::Cast(ty, values)));
        }
        for (code, name) in [
            ("dc", "dynamic_cast"),
            ("sc", "static_cast"),
            ("cc", "const_cast"),
            ("rc", "reinterpret_cast"),
        ] {
            if self.accept(code) {
                let ty = self.ty()?;
                return Some(Rc::new(Node::NamedCast(name, ty, self.expression()?)));
            }
        }
        if self.accept("gs") {
            return Some(Rc::new(Node::Prefixed("::", self.expression()?)));
        }
        if self.accept("cl") || self.accept("cp") {
            let callee = self.expression()?;
            return Some(Rc::new(Node::Call(callee, self.expressions("E")?)));
        }
        if matches!((self.peek(), self.peek_at(1)), (b'n', b'w' | b'a')) {
            self.position += 2;
            let placement = self.expressions("_")?;
            let ty = self.ty()?;
            let init = if self.accept("E") {
                None
            } else if self.accept("pi") {
                Some(self.expressions("E")?)
            } else {
                return None;
            };
            return Some(Rc::new(Node::New(placement, ty, init)));
        }
        if matches!((self.peek(), self.peek_at(1)), (b'd', b't') | (b'p', b't')) {
            let symbol = if self.peek() == b'd' { "." } else { "->" };
            self.position += 2;
            let object = self.expression()?;
            let member = self.unresolved_name()?;
            return Some(Rc::new(Node::Binary(object, symbol, member)));
        }
        let (code, symbol, arity) = self.operator()?;
        Some(Rc::new(match arity {
            1 => {
                if matches!(code, "pp" | "mm") && !self.accept("_") {
                    return Some(Rc::new(Node::Postfix(self.expression()?, symbol)));
                }
                Node::Unary(symbol, self.expression()?)
            }
            2 => {
                let first = self.expression()?;
                Node::Binary(first, symbol, self.expression()?)
            }
            _ => {
                let condition = self.expression()?;
                let first = self.expression()?;
                Node::Conditional(condition, first, self.expression()?)
            }
        }))
    }

    fn unresolved_scope(&mut self) -> Option<Name> {
        let mut scope = self.base_name()?;
        while !self.accept("E") {
            scope = Rc::new(Node::Scope(scope, self.base_name()?));
        }
        Some(scope)
    }

    fn base_name(&mut self) -> Option<Name> {
        self.accept("on");
        let name = self.unqualified_name(None)?;
        if self.peek() == b'I' {
            return self.template(name);
        }
        Some(name)
    }

    fn unresolved_name(&mut self) -> Option<Name> {
        if matches!((self.peek(), self.peek_at(1)), (b's', b'r') | (b'g', b's')) {
            return self.expression();
        }
        if self.accept("dn") {
            let name = self.source_name()?;
            return Some(Rc::new(Node::Prefixed("~", name)));
        }
        self.base_name()
    }
}

// Whether the type of the function starts with the one it returns: it is a
// template, and not a constructor, a destructor or a conversion.
fn has_result(name: &Node) -> bool {
    match name {
        Node::Local(_, entity) => has_result(entity),
        Node::Template(name, _) => !is_special_member(name),
        _ => false,
    }
}

fn is_special_member(name: &Node) -> bool {
    match name {
        Node::Scope(_, member) => is_special_member(member),
        Node::Tagged(name, _) => is_special_member(name),
        Node::Constructor(_) | Node::Destructor(_) | Node::Conversion(_) => true,
        _ => false,
    }
}

// The arguments that the template parameters of the type of a function are.
fn arguments_of(name: &Node) -> Option<&Vec<Name>> {
    match name {
        Node::Template(_, arguments) => Some(arguments),
        Node::Scope(_, member) => match &**member {
            Node::Conversion(_) => arguments_of(member),
            _ => None,
        },
        Node::Local(_, entity) => arguments_of(entity),
        _ => None,
    }
}

// Writes a declaration around what it declares: first what precedes it, and
// then what follows it.
struct Printer {
    out: String,
    arguments: Vec<Vec<Name>>,
    // The element of the packs that is written.
    pack_index: Option<usize>,
    // The length after the last removal of a separator before an empty pack.
    truncated: usize,
    depth: usize,
}

impl Printer {
    fn resolve(&self, node: &Name) -> Name {
        let mut node = node.clone();
        for _ in 0..MAX_DEPTH {
            node = match &*node {
                Node::Parameter(index) => {
                    let Some(argument) = self.arguments.last().and_then(|all| all.get(*index))
                    else {
                        return node;
                    };
                    argument.clone()
                }
                Node::Pack(elements) => {
                    let Some(element) = self.pack_index.and_then(|index| elements.get(index))
                    else {
                        return node;
                    };
                    element.clone()
                }
                _ => return node,
            };
        }
        node
    }

    // The argument of a template parameter is written without those that it is
    // for, as its own parameters are others.
    fn is_function(&self, node: &Name) -> bool {
        match &*self.resolve(node) {
            Node::Function(_) => true,
            Node::Qualified(inner, _) => self.is_function(inner),
            _ => false,
        }
    }

    fn is_array(&self, node: &Name) -> bool {
        match &*self.resolve(node) {
            Node::Array(..) => true,
            Node::Qualified(inner, _) => self.is_array(inner),
            _ => false,
        }
    }

    fn print(&mut self, node: &Name) -> Option<()> {
        self.left(node)?;
        self.right(node)
    }

    fn list(&mut self, nodes: &[Name]) -> Option<()> {
        let mut is_first = true;
        for node in nodes {
            let length = self.out.len();
            if !is_first {
                self.out.push_str(", ");
            }
            let start = self.out.len();
            self.print(node)?;
            if self.out.len() == start && self.is_empty_pack(node) {
                self.out.truncate(length);
                self.truncated = length;
            } else {
                is_first = false;
            }
        }
        Some(())
    }

    fn is_empty_pack(&self, node: &Name) -> bool {
        match &**node {
            Node::Pack(elements) => elements.iter().all(|element| self.is_empty_pack(element)),
            Node::Expansion(pattern) => self.pack_length(pattern) == Some(0),
            Node::Parameter(_) => {
                let resolved = self.resolve(node);
                matches!(&*resolved, Node::Pack(_)) && self.is_empty_pack(&resolved)
            }
            _ => false,
        }
    }

    // The number of elements of a pack that the pattern of an expansion uses.
    fn pack_length(&self, node: &Name) -> Option<usize> {
        let of = |node: &Name| self.pack_length(node);
        let all = |nodes: &[Name]| nodes.iter().find_map(of);
        match &**node {
            Node::Parameter(index) => match &**self.arguments.last()?.get(*index)? {
                Node::Pack(elements) => Some(elements.len()),
                _ => None,
            },
            Node::Scope(first, second)
            | Node::Local(first, second)
            | Node::MemberPointer(first, second)
            | Node::Binary(first, _, second)
            | Node::NamedCast(_, first, second)
            | Node::Vendor(first, second) => of(first).or_else(|| of(second)),
            Node::Template(name, arguments) => of(name).or_else(|| all(arguments)),
            Node::Qualified(inner, _)
            | Node::Pointer(inner)
            | Node::Reference(inner, _)
            | Node::Suffixed(inner, _)
            | Node::Array(_, inner)
            | Node::Unary(_, inner)
            | Node::Postfix(inner, _)
            | Node::Enclosed(_, inner, _)
            | Node::Prefixed(_, inner)
            | Node::Tagged(inner, _) => of(inner),
            Node::Function(function) => function
                .result
                .as_ref()
                .and_then(of)
                .or_else(|| all(&function.parameters)),
            Node::Call(callee, arguments) | Node::Cast(callee, arguments) => {
                of(callee).or_else(|| all(arguments))
            }
            Node::Braces(ty, arguments) => ty.as_ref().and_then(of).or_else(|| all(arguments)),
            Node::Conditional(first, second, third) => {
                of(first).or_else(|| of(second)).or_else(|| of(third))
            }
            _ => None,
        }
    }

    // Writes what an argument of a template is, whose parameters, if any, are
    // those of what encloses the template.
    fn parameter(&mut self, node: &Name, is_left: bool) -> Option<()> {
        let resolved = self.resolve(node);
        if let Node::Parameter(_) = &*resolved {
            // The parameter of a generic lambda, or one that isn't known.
            let Node::Parameter(index) = &*resolved else {
                return None;
            };
            if is_left {
                self.out.push_str(&format!("auto:{}", index + 1));
            }
            return Some(());
        }
        self.outside(|this| {
            if is_left {
                this.left(&resolved)
            } else {
                this.right(&resolved)
            }
        })
    }

    fn outside(&mut self, print: impl FnOnce(&mut Self) -> Option<()>) -> Option<()> {
        let arguments = self.arguments.pop();
        let pack_index = self.pack_index.take();
        let result = print(self);
        self.pack_index = pack_index;
        self.arguments.extend(arguments);
        result
    }

    fn qualifiers(&mut self, qualifiers: Qualifiers) {
        if qualifiers.is_const {
            self.out.push_str(" const");
        }
        if qualifiers.is_volatile {
            self.out.push_str(" volatile");
        }
        if qualifiers.is_restrict {
            self.out.push_str(" restrict");
        }
    }

    // The reference that a reference to a type is.
    fn reference(
        &mut self,
        inner: &Name,
        is_rvalue: bool,
        print: impl FnOnce(&mut Self, &Name, bool) -> Option<()>,
    ) -> Option<()> {
        let mut target = inner.clone();
        let mut is_rvalue = is_rvalue;
        while let Node::Reference(other, other_is_rvalue) = &*self.resolve(&target) {
            is_rvalue &= *other_is_rvalue;
            target = other.clone();
        }
        // That of an argument isn't in the template.
        if !Rc::ptr_eq(&target, inner) && matches!(**inner, Node::Parameter(_)) {
            return self.outside(|this| print(this, &target, is_rvalue));
        }
        print(self, &target, is_rvalue)
    }

    fn declarator_left(&mut self, inner: &Name, symbol: &str) -> Option<()> {
        self.left(inner)?;
        if self.is_array(inner) {
            self.out.push(' ');
        }
        if self.is_array(inner) || self.is_function(inner) {
            self.out.push('(');
        }
        self.out.push_str(symbol);
        Some(())
    }

    fn declarator_right(&mut self, inner: &Name) -> Option<()> {
        if self.is_array(inner) || self.is_function(inner) {
            self.out.push(')');
        }
        self.right(inner)
    }

    fn function_right(&mut self, function: &FunctionType) -> Option<()> {
        self.out.push('(');
        let is_void = matches!(&function.parameters[..], [only]
            if matches!(&**only, Node::Text(name) if name == "void"));
        if !is_void {
            self.list(&function.parameters)?;
        }
        self.out.push(')');
        if let Some(result) = &function.result {
            self.right(result)?;
        }
        self.qualifiers(function.qualifiers);
        if !function.reference.is_empty() {
            self.out.push(' ');
            self.out.push_str(function.reference);
        }
        if function.is_transaction_safe {
            self.out.push_str(" transaction_safe");
        }
        if let Some(exceptions) = &function.exceptions {
            self.print(exceptions)?;
        }
        Some(())
    }

    fn template_arguments(&mut self, arguments: &[Name]) -> Option<()> {
        if self.out.ends_with('<') {
            self.out.push(' ');
        }
        self.out.push('<');
        self.list(arguments)?;
        // As libstdc++, not after an empty pack.
        if self.out.ends_with('>') && self.truncated != self.out.len() {
            self.out.push(' ');
        }
        self.out.push('>');
        Some(())
    }

    // The name of a class that its constructors have.
    fn class_name(&mut self, class: &Name) -> Option<()> {
        match &**class {
            Node::Scope(_, member) | Node::Local(_, member) => self.class_name(member),
            Node::Template(name, _) | Node::Tagged(name, _) => self.class_name(name),
            Node::Abbreviation(_, constructor) => {
                self.out.push_str(constructor);
                Some(())
            }
            _ => self.print(class),
        }
    }

    fn operand(&mut self, node: &Name) -> Option<()> {
        let is_simple = matches!(
            &**node,
            Node::Text(_) | Node::Scope(..) | Node::FunctionParameter(_) | Node::Braces(..)
        );
        if is_simple {
            return self.print(node);
        }
        self.out.push('(');
        self.print(node)?;
        self.out.push(')');
        Some(())
    }

    fn literal(&mut self, ty: &Name, value: &str) -> Option<()> {
        let (sign, digits) = match value.strip_prefix('n') {
            Some(digits) => ("-", digits),
            None => ("", value),
        };
        if let Node::Text(name) = &**ty {
            let suffix = match name.as_str() {
                "bool" if value == "0" || value == "1" => {
                    self.out
                        .push_str(if value == "1" { "true" } else { "false" });
                    return Some(());
                }
                "int" => Some(""),
                "unsigned int" => Some("u"),
                "long" => Some("l"),
                "unsigned long" => Some("ul"),
                "long long" => Some("ll"),
                "unsigned long long" => Some("ull"),
                _ => None,
            };
            if let Some(suffix) = suffix {
                self.out.push_str(sign);
                self.out.push_str(digits);
                self.out.push_str(suffix);
                return Some(());
            }
        }
        self.out.push('(');
        self.print(ty)?;
        self.out.push(')');
        self.out.push_str(sign);
        if matches!(&**ty, Node::Text(name)
            if matches!(name.as_str(), "float" | "double" | "long double" | "__float128"))
        {
            self.out.push('[');
            self.out.push_str(digits);
            self.out.push(']');
        } else {
            self.out.push_str(digits);
        }
        Some(())
    }

    fn left(&mut self, node: &Name) -> Option<()> {
        if self.depth >= 4 * MAX_DEPTH || self.out.len() > MAX_LENGTH {
            return None;
        }
        self.depth += 1;
        let result = self.left_at_depth(node);
        self.depth -= 1;
        result
    }

    fn left_at_depth(&mut self, node: &Name) -> Option<()> {
        match &**node {
            Node::Text(name) => self.out.push_str(name),
            Node::Abbreviation(name, _) => self.out.push_str(name),
            Node::Scope(scope, member) | Node::Local(scope, member) => {
                self.print(scope)?;
                self.out.push_str("::");
                self.print(member)?;
            }
            Node::Template(name, arguments) => {
                self.print(name)?;
                self.template_arguments(arguments)?;
            }
            Node::Tagged(name, tag) => {
                self.print(name)?;
                self.out.push_str("[abi:");
                self.out.push_str(tag);
                self.out.push(']');
            }
            Node::Parameter(_) => self.parameter(node, true)?,
            Node::FunctionParameter(None) => self.out.push_str("this"),
            Node::FunctionParameter(Some(index)) => self.out.push_str(&format!("{{parm#{index}}}")),
            Node::Pack(elements) => match self.pack_index {
                Some(index) if index < elements.len() => {
                    self.print(&elements[index])?;
                }
                _ => self.list(elements)?,
            },
            Node::Expansion(pattern) => {
                let Some(length) = self.pack_length(pattern) else {
                    self.operand(pattern)?;
                    self.out.push_str("...");
                    return Some(());
                };
                let outer = self.pack_index;
                for index in 0..length {
                    if index != 0 {
                        self.out.push_str(", ");
                    }
                    self.pack_index = Some(index);
                    self.print(pattern)?;
                }
                self.pack_index = outer;
            }
            Node::PackLength(pack) => {
                let length = self.pack_length(pack).unwrap_or(0);
                self.out.push_str(&length.to_string());
            }
            Node::Constructor(class) => self.class_name(class)?,
            Node::Destructor(class) => {
                self.out.push('~');
                self.class_name(class)?;
            }
            Node::Conversion(ty) => {
                self.out.push_str("operator ");
                self.print(ty)?;
            }
            Node::LiteralOperator(suffix) => {
                self.out.push_str("operator\"\" ");
                self.out.push_str(suffix);
            }
            Node::Operator(symbol) => {
                self.out.push_str("operator");
                if symbol.starts_with(|c: char| c.is_ascii_lowercase()) {
                    self.out.push(' ');
                }
                self.out.push_str(symbol.trim_end());
            }
            Node::Lambda(parameters, index) => {
                self.out.push_str("{lambda(");
                let arguments = std::mem::take(&mut self.arguments);
                let is_void = matches!(&parameters[..], [only]
                    if matches!(&**only, Node::Text(name) if name == "void"));
                if !is_void {
                    self.list(parameters)?;
                }
                self.arguments = arguments;
                self.out.push_str(&format!(")#{index}}}"));
            }
            Node::Unnamed(index) => self.out.push_str(&format!("{{unnamed type#{index}}}")),
            Node::Bindings(names) => {
                self.out.push('[');
                self.list(names)?;
                self.out.push(']');
            }
            Node::Qualified(inner, qualifiers) => {
                // Those that the type has aren't written twice.
                let mut qualifiers = *qualifiers;
                if let Node::Qualified(_, inner) = &*self.resolve(inner) {
                    qualifiers.is_const &= !inner.is_const;
                    qualifiers.is_volatile &= !inner.is_volatile;
                    qualifiers.is_restrict &= !inner.is_restrict;
                }
                self.left(inner)?;
                self.qualifiers(qualifiers);
            }
            Node::Vendor(inner, qualifier) => {
                self.left(inner)?;
                self.out.push(' ');
                self.print(qualifier)?;
            }
            Node::Pointer(inner) => self.declarator_left(inner, "*")?,
            Node::Reference(inner, is_rvalue) => {
                self.reference(inner, *is_rvalue, |this, inner, is_rvalue| {
                    this.declarator_left(inner, if is_rvalue { "&&" } else { "&" })
                })?;
            }
            Node::MemberPointer(class, member) => {
                self.left(member)?;
                self.out
                    .push(if self.is_function(member) || self.is_array(member) {
                        '('
                    } else {
                        ' '
                    });
                self.print(class)?;
                self.out.push_str("::*");
            }
            Node::Array(_, element) => self.left(element)?,
            Node::Function(function) => {
                if let Some(result) = &function.result {
                    self.left(result)?;
                    self.out.push(' ');
                }
            }
            Node::Suffixed(inner, suffix) => {
                self.print(inner)?;
                self.out.push_str(suffix);
            }
            Node::Vector(size, element) => {
                self.print(element)?;
                self.out.push_str(" __vector(");
                self.print(size)?;
                self.out.push(')');
            }
            Node::Encoding(name, function) => {
                let arguments = arguments_of(name).cloned();
                let has_arguments = arguments.is_some();
                self.arguments.extend(arguments);
                if let Some(result) = &function.result {
                    self.left(result)?;
                    self.out.push(' ');
                }
                let hidden = if has_arguments && !uses_arguments(name) {
                    self.arguments.pop()
                } else {
                    None
                };
                self.print(name)?;
                self.arguments.extend(hidden);
                self.function_right(function)?;
                if has_arguments {
                    self.arguments.pop();
                }
            }
            Node::Prefixed(prefix, inner) => {
                self.out.push_str(prefix);
                self.print(inner)?;
            }
            Node::Between(prefix, first, separator, second) => {
                self.out.push_str(prefix);
                self.print(first)?;
                self.out.push_str(separator);
                self.print(second)?;
            }
            Node::Clone(name, suffix) => {
                self.print(name)?;
                self.out.push_str(&format!(" [clone {suffix}]"));
            }
            Node::Literal(ty, value) => self.literal(ty, value)?,
            Node::Unary(symbol, operand) => {
                self.out.push_str(symbol);
                match &**operand {
                    // The address of a function is written without its type.
                    Node::Encoding(name, function)
                        if *symbol == "&"
                            && function.qualifiers.is_empty()
                            && function.reference.is_empty() =>
                    {
                        self.print(name)?
                    }
                    _ => self.operand(operand)?,
                }
            }
            Node::Postfix(operand, symbol) => {
                self.operand(operand)?;
                self.out.push_str(symbol);
            }
            Node::Binary(first, symbol, second) => {
                let is_greater = *symbol == ">";
                if is_greater {
                    self.out.push('(');
                }
                self.operand(first)?;
                if *symbol == "[]" {
                    self.out.push('[');
                    self.print(second)?;
                    self.out.push(']');
                } else {
                    self.out.push_str(symbol);
                    self.operand(second)?;
                }
                if is_greater {
                    self.out.push(')');
                }
            }
            Node::Conditional(condition, first, second) => {
                self.operand(condition)?;
                self.out.push('?');
                self.operand(first)?;
                self.out.push_str(" : ");
                self.operand(second)?;
            }
            Node::Call(callee, arguments) => {
                match &**callee {
                    Node::Encoding(name, _) => self.print(name)?,
                    _ => self.operand(callee)?,
                }
                self.out.push('(');
                self.list(arguments)?;
                self.out.push(')');
            }
            Node::Cast(ty, values) => {
                self.out.push('(');
                self.print(ty)?;
                self.out.push_str(")(");
                self.list(values)?;
                self.out.push(')');
            }
            Node::NamedCast(cast, ty, value) => {
                self.out.push_str(cast);
                self.out.push('<');
                self.print(ty)?;
                self.out.push_str(">(");
                self.print(value)?;
                self.out.push(')');
            }
            Node::Braces(ty, values) => {
                if let Some(ty) = ty {
                    self.print(ty)?;
                }
                self.out.push('{');
                self.list(values)?;
                self.out.push('}');
            }
            Node::Enclosed(open, inner, close) => {
                self.out.push_str(open);
                self.print(inner)?;
                self.out.push_str(close);
            }
            Node::New(placement, ty, init) => {
                self.out.push_str("new ");
                if !placement.is_empty() {
                    self.out.push('(');
                    self.list(placement)?;
                    self.out.push_str(") ");
                }
                self.print(ty)?;
                if let Some(init) = init {
                    self.out.push('(');
                    self.list(init)?;
                    self.out.push(')');
                }
            }
            Node::Fold(first, symbol, second) => {
                self.out.push('(');
                match first {
                    Some(first) => self.operand(first)?,
                    None => self.out.push_str("..."),
                }
                self.out.push_str(symbol);
                if first.is_some() && second.is_some() {
                    self.out.push_str("...");
                    self.out.push_str(symbol);
                }
                match second {
                    Some(second) => self.operand(second)?,
                    None => self.out.push_str("..."),
                }
                self.out.push(')');
            }
        }
        Some(())
    }

    fn right(&mut self, node: &Name) -> Option<()> {
        if self.depth >= 4 * MAX_DEPTH {
            return None;
        }
        self.depth += 1;
        let result = self.right_at_depth(node);
        self.depth -= 1;
        result
    }

    fn right_at_depth(&mut self, node: &Name) -> Option<()> {
        match &**node {
            Node::Parameter(_) => self.parameter(node, false),
            Node::Qualified(inner, _) | Node::Vendor(inner, _) => self.right(inner),
            Node::Pointer(inner) => self.declarator_right(inner),
            Node::Reference(inner, is_rvalue) => {
                self.reference(inner, *is_rvalue, |this, inner, _| {
                    this.declarator_right(inner)
                })
            }
            Node::MemberPointer(_, member) => self.declarator_right(member),
            Node::Array(size, element) => {
                if !self.out.ends_with(']') {
                    self.out.push(' ');
                }
                self.out.push('[');
                if let Some(size) = size {
                    self.print(size)?;
                }
                self.out.push(']');
                self.right(element)
            }
            Node::Function(function) => self.function_right(function),
            _ => Some(()),
        }
    }
}

// Whether a name has the type of a conversion, which may use its arguments.
fn uses_arguments(name: &Node) -> bool {
    match name {
        Node::Conversion(_) => true,
        Node::Scope(_, member) | Node::Local(_, member) => uses_arguments(member),
        Node::Template(name, _) | Node::Tagged(name, _) => uses_arguments(name),
        _ => false,
    }
}

/// The declaration that a mangled name, or a mangled type, stands for, or
/// `None` if it isn't one.
pub fn demangle(mangled: &[u8]) -> Option<String> {
    let mut parser = Parser {
        text: mangled,
        position: 0,
        substitutions: Vec::new(),
        depth: 0,
        is_conversion: false,
    };
    let node = if parser.accept("_Z") {
        let mut node = parser.encoding(true)?;
        // A function that the compiler made of another one.
        while parser.peek() == b'.' {
            let start = parser.position;
            parser.position += 1;
            while matches!(parser.peek(), b'a'..=b'z' | b'A'..=b'Z' | b'_') {
                parser.position += 1;
            }
            while parser.peek() == b'.' && parser.peek_at(1).is_ascii_digit() {
                parser.position += 1;
                parser.number()?;
            }
            if parser.position == start + 1 {
                parser.number()?;
            }
            let suffix = String::from_utf8_lossy(&mangled[start..parser.position]);
            node = Rc::new(Node::Clone(node, suffix.into()));
        }
        node
    } else {
        parser.ty()?
    };
    if parser.position != mangled.len() {
        return None;
    }
    let mut printer = Printer {
        out: String::new(),
        arguments: Vec::new(),
        pack_index: None,
        truncated: 0,
        depth: 0,
    };
    printer.print(&node)?;
    Some(printer.out)
}
