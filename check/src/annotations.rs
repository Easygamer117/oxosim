use ruff_db::diagnostic::{Annotation, Diagnostic, DiagnosticId, LintName, Severity, Span};
use ruff_db::parsed::parsed_module;
use ruff_python_ast::statement_visitor::{StatementVisitor, walk_stmt};
use ruff_python_ast::{Identifier, Stmt, StmtFunctionDef};
use ty_python_core::ProgramFile;

use crate::database::Database;

const PARAMETER: LintName = LintName::of("missing-parameter-annotation");
const RETURN: LintName = LintName::of("missing-return-annotation");

pub fn check(db: &Database, file: ProgramFile<'_>) -> Vec<Diagnostic> {
    let module = parsed_module(db, file.python_file(db)).load(db);
    // Functions may be incomplete.
    if !module.errors().is_empty() {
        return Vec::new();
    }
    let mut visitor = Visitor {
        span: Span::from(file.file(db)),
        in_class: false,
        diagnostics: Vec::new(),
    };
    visitor.visit_body(module.suite());
    visitor.diagnostics
}

struct Visitor {
    span: Span,
    in_class: bool,
    diagnostics: Vec<Diagnostic>,
}

impl<'a> StatementVisitor<'a> for Visitor {
    fn visit_stmt(&mut self, stmt: &'a Stmt) {
        let outer = self.in_class;
        match stmt {
            Stmt::FunctionDef(function) => {
                self.check_function(function);
                self.in_class = false;
            }
            Stmt::ClassDef(_) => self.in_class = true,
            _ => {}
        }
        walk_stmt(self, stmt);
        self.in_class = outer;
    }
}

impl Visitor {
    fn check_function(&mut self, function: &StmtFunctionDef) {
        let is_static = function.decorator_list.iter().any(|decorator| {
            decorator
                .expression
                .as_name_expr()
                .is_some_and(|name| name.id == "staticmethod")
        });
        // `self` or `cls`
        let implicit = usize::from(self.in_class && !is_static);

        for parameter in function.parameters.iter().skip(implicit) {
            let parameter = parameter.as_parameter();
            if parameter.annotation.is_none() {
                let message = format!("Parameter `{}` has no type annotation", parameter.name);
                self.report(PARAMETER, message, &parameter.name);
            }
        }
        // The return type of a constructor is always `None`.
        let is_constructor = self.in_class && function.name.as_str() == "__init__";
        if function.returns.is_none() && !is_constructor {
            let message = format!("Function `{}` has no return type annotation", function.name);
            self.report(RETURN, message, &function.name);
        }
    }

    fn report(&mut self, lint: LintName, message: String, name: &Identifier) {
        let mut diagnostic = Diagnostic::new(DiagnosticId::Lint(lint), Severity::Error, message);
        diagnostic.annotate(Annotation::primary(
            self.span.clone().with_range(name.range),
        ));
        if lint == RETURN {
            diagnostic.help("Use `-> None` if the function returns nothing");
        }
        self.diagnostics.push(diagnostic);
    }
}
