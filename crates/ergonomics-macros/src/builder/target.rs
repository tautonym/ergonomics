//! Resolve frontend metadata without changing the shared state machine.

use super::*;

pub(super) struct ResolvedTarget {
    pub owner: Type,
    pub return_ty: Type,
    pub invocation: Option<ExprPath>,
    pub function: Option<Box<FunctionTarget>>,
    pub constructor: Option<Box<ConstructorTarget>>,
    pub method: Option<Box<MethodTarget>>,
}

impl ResolvedTarget {
    pub(super) fn new(target: Target, fallback: Type) -> Self {
        match target {
            Target::Struct => Self {
                owner: fallback.clone(),
                return_ty: fallback,
                invocation: None,
                function: None,
                constructor: None,
                method: None,
            },
            Target::Constructor(value) => Self {
                owner: value.target_ty.clone(),
                return_ty: value.return_ty.clone(),
                invocation: Some(value.constructor.clone()),
                function: None,
                constructor: Some(value),
                method: None,
            },
            Target::Function(value) => Self {
                owner: fallback,
                return_ty: value.return_ty.clone(),
                invocation: Some(ExprPath {
                    attrs: Vec::new(),
                    qself: None,
                    path: value.function.clone(),
                }),
                function: Some(value),
                constructor: None,
                method: None,
            },
            Target::Method(value) => Self {
                owner: value.owner.clone(),
                return_ty: value.return_ty.clone(),
                invocation: Some(value.method.clone()),
                function: None,
                constructor: None,
                method: Some(value),
            },
        }
    }
}
