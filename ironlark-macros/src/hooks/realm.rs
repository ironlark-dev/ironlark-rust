//! The two halves, and the hooks of the contract that each half can have.

use proc_macro2::TokenStream;
use quote::quote;

/// The half that a `hooks!` line is in.
#[derive(Clone, Copy)]
pub(crate) enum Realm {
    Server,
    Client,
}

/// One hook of the contract: its name and its inputs.
pub(crate) struct ContractHook {
    pub(crate) name: &'static str,
    pub(crate) inputs: &'static [Input],
}

/// One input of a hook: its name and its type.
pub(crate) struct Input {
    pub(crate) name: &'static str,
    pub(crate) kind: Kind,
}

#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Context,
    Player,
    LeaveReason,
    Number,
    Entity,
    Vec3,
    PhysicsObject,
    ContactEdge,
    OptionalEntity,
    InputEdge,
}

impl Kind {
    pub(crate) fn tokens(self) -> TokenStream {
        match self {
            Self::Context => quote!(::ironlark::Context),
            Self::Player => quote!(::ironlark::server::Player),
            Self::LeaveReason => quote!(::ironlark::server::LeaveReason),
            Self::Number => quote!(f32),
            Self::Entity => quote!(::ironlark::Entity),
            Self::Vec3 => quote!(::ironlark::Vec3),
            Self::PhysicsObject => quote!(::ironlark::PhysicsObject),
            Self::ContactEdge => quote!(::ironlark::server::ContactEdge),
            Self::OptionalEntity => quote!(::core::option::Option<::ironlark::Entity>),
            Self::InputEdge => quote!(::ironlark::client::InputEdge),
        }
    }
}

const fn input(name: &'static str, kind: Kind) -> Input {
    Input { name, kind }
}

const fn hook(name: &'static str, inputs: &'static [Input]) -> ContractHook {
    ContractHook { name, inputs }
}

const CTX: Input = input("ctx", Kind::Context);
const PLAYER: Input = input("player", Kind::Player);
const DT: Input = input("dt", Kind::Number);

const SERVER: &[ContractHook] = &[
    hook("init", &[]),
    hook("on_join", &[CTX, PLAYER]),
    hook(
        "on_leave",
        &[CTX, PLAYER, input("reason", Kind::LeaveReason)],
    ),
    hook("on_tick", &[CTX, DT]),
    hook(
        "on_interact",
        &[
            CTX,
            PLAYER,
            input("entity", Kind::Entity),
            input("hit_point", Kind::Vec3),
            input("distance", Kind::Number),
        ],
    ),
    hook(
        "on_contact",
        &[
            CTX,
            input("entity", Kind::Entity),
            input("other", Kind::PhysicsObject),
            input("point", Kind::Vec3),
            input("edge", Kind::ContactEdge),
        ],
    ),
    hook(
        "on_control_changed",
        &[
            CTX,
            PLAYER,
            input("previous", Kind::OptionalEntity),
            input("current", Kind::OptionalEntity),
        ],
    ),
];

const CLIENT: &[ContractHook] = &[hook("init", &[]), hook("on_tick", &[CTX, DT])];

/// The inputs of an input hook of the client half.
pub(crate) const INPUT_HOOK: &[Input] = &[CTX, input("edge", Kind::InputEdge)];

impl Realm {
    pub(crate) fn contract(self) -> &'static [ContractHook] {
        match self {
            Self::Server => SERVER,
            Self::Client => CLIENT,
        }
    }

    pub(crate) fn hook(self, name: &str) -> Option<&'static ContractHook> {
        self.contract().iter().find(|hook| hook.name == name)
    }

    /// The word in `ironlark::<half>::hooks!` and in `[declares.<half>]`.
    pub(crate) fn section(self) -> &'static str {
        match self {
            Self::Server => "server",
            Self::Client => "client",
        }
    }
}

/// The hook names of the contract that a server half can have. An input hook of the client half
/// must not have one of these names.
pub(crate) fn server_names() -> impl Iterator<Item = &'static str> {
    SERVER.iter().map(|hook| hook.name)
}

/// A list of names for an error message.
pub(crate) fn named<'a>(names: impl Iterator<Item = &'a str>) -> String {
    let mut said = String::new();
    for name in names {
        if !said.is_empty() {
            said.push_str(", ");
        }
        said.push('`');
        said.push_str(name);
        said.push('`');
    }
    if said.is_empty() {
        said.push_str("none");
    }
    said
}
