//! The functions that give the `id` of a name. A mod gets the `id` of a name
//! one time, and each verb uses the `id`. An `id` is correct only in its
//! session. Do not keep it after the session.
//!
//! A hook has no function here, because a mod does not get a hook by its name.

use crate::error::Result;
use crate::host::resolve as host;
use crate::ids::{
    AnimationId, ArchetypeId, ComponentId, FieldId, ModelId, RequestId, SignalId, SoundId,
    SourceId, StateId, StateMachineId,
};

/// The number of a declared signal. Only the SDK uses it, through the `NAME` of the type.
pub(crate) fn signal(name: &str) -> Result<SignalId> {
    host::signal(name)
}

/// The number of a declared request. Only the SDK uses it, through the `NAME` of the type.
pub(crate) fn request(name: &str) -> Result<RequestId> {
    host::request(name)
}

/// The session's number for a sound, from the name a declaration gives it.
///
/// The route for a name nothing can know while the crate compiles. A mod's own
/// declared sounds arrive as items a play takes directly, resolved once behind
/// their own cell, so a mod playing a sound it ships itself never calls this.
/// What is left for it is a name settled at run time, and another mod's sound,
/// written in full as `"author:mod/sound/name"`. This mod's manifest does not
/// list what another mod ships, so there is no item to mint and the name has to
/// be carried as text until the session can answer it.
///
/// A bare name is this mod's own declaration. A name carrying `:` names
/// another mod's sound and is checked against that mod's manifest instead,
/// which is how one mod plays a sound another mod ships.
///
/// It belongs to no realm and both doors carry it,
/// [`server::resolve`](crate::server::resolve) and
/// [`client::resolve`](crate::client::resolve) alike. The id it answers is
/// taken by the server realm's [`audio::play`](crate::server::audio::play),
/// which every participant hears, and by the client realm's
/// [`audio::play`](crate::client::audio::play), which this machine alone
/// hears. What may be played, and how it is named, is the same on both.
///
/// Resolve once and keep the answer. A resolve is a crossing into the host, so
/// one inside a per-press or per-tick path pays it every time. The id is `Copy`
/// and session-scoped, and it hands out no number, so nothing can fill a schema
/// field with it and no payload or save can carry one. See [`SoundId`].
///
/// The listing below imports the server realm's prelude. A client half writes
/// the same call under [`client::prelude`](crate::client::prelude), which
/// carries `resolve`, `audio`, [`State`](crate::State), [`SoundId`] and
/// [`SoundBus`](crate::SoundBus) as well.
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The `State` value that keeps the `id` for all of the session.
/// ironlark::state! {
///     static ALARM: Option<SoundId> = None;
/// }
///
/// // The full name of a sound of a different mod. It has the author, the mod, the
/// // type, and the name from `sounds` in the `mod.toml` of that mod.
/// async fn sound_the_alarm() {
///     let id = match ALARM.get() {
///         Some(id) => id,
///         None => match resolve::sound("author:mod/sound/alarm") {
///             Ok(id) => {
///                 ALARM.set(Some(id));
///                 id
///             }
///             Err(e) => {
///                 log::error!("this session carries no such sound: {e}");
///                 return;
///             }
///         },
///     };
///     if let Err(e) = audio::play(id, SoundBus::Effects).await {
///         log::warn!("the alarm was not heard: {e}");
///     }
/// }
/// ```
///
/// # What refuses
///
/// [`NotDeclared`](crate::ErrorKind::NotDeclared), when nobody declares
/// the name. This mod naming a sound absent from its own `[declares]` sounds
/// is one case, naming another mod's sound that mod does not declare is the
/// other, and the message says which. An undeclared sound dies here, by name,
/// instead of playing as silence nobody can account for.
pub fn sound(name: &str) -> Result<SoundId> {
    host::sound(name)
}

/// The session's number for a declared model, named by its `id` for this mod's
/// own or `author:mod/model/<id>` for another mod's.
///
/// A mod's own models arrive as the items `declares!` mints, which resolve
/// themselves once, so this is for a name this manifest cannot know. See
/// [`ModelId`].
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The mod finds it one time in `init` and keeps it. The `id` is `Copy`.
/// ironlark::state! {
///     static HAT: Option<ModelId> = None;
/// }
///
/// fn learn_the_hat() {
///     match resolve::model("author:mod/model/hat") {
///         Ok(id) => HAT.set(Some(id)),
///         Err(e) => log::error!("this session names no such model: {e}"),
///     }
/// }
/// ```
///
/// # What refuses
///
/// A name no `[[declares.model]]` block of an enabled mod declares, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared).
pub fn model(name: &str) -> Result<ModelId> {
    host::model(name)
}

/// The session's number for a declared animation, named by its block's `id`
/// for this mod's own or `author:mod/animation/<id>` for another mod's.
///
/// A mod's own animations arrive as the items `declares!` mints, which resolve
/// themselves once, so this is for a name this manifest cannot know. See
/// [`AnimationId`].
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The mod finds it one time in `init` and keeps it. The `id` is `Copy`.
/// ironlark::state! {
///     static WAVE: Option<AnimationId> = None;
/// }
///
/// fn learn_the_wave() {
///     match resolve::animation("author:mod/animation/wave") {
///         Ok(id) => WAVE.set(Some(id)),
///         Err(e) => log::error!("this session names no such animation: {e}"),
///     }
/// }
/// ```
///
/// # What refuses
///
/// A name no `[[declares.animation]]` block of an enabled mod declares, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared).
pub fn animation(name: &str) -> Result<AnimationId> {
    host::animation(name)
}

/// The session's number for a declared archetype, named by its `id` for this
/// mod's own or `author:mod/archetype/<id>` for another mod's.
///
/// A mod's own archetypes arrive as the items `declares!` mints, which resolve
/// themselves once, so this is for an archetype this manifest cannot know:
/// another mod's, or one settled at run time. The answer is what
/// [`Entity::spawn`](crate::Entity::spawn) takes. See [`ArchetypeId`].
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The mod finds it one time in `init` and keeps it. The `id` is `Copy`.
/// ironlark::state! {
///     static CRATE: Option<ArchetypeId> = None;
/// }
///
/// fn learn_the_crate() {
///     match resolve::archetype("author:mod/archetype/crate") {
///         Ok(id) => CRATE.set(Some(id)),
///         Err(e) => log::error!("this session names no such archetype: {e}"),
///     }
/// }
/// ```
///
/// # What refuses
///
/// A name no `[[declares.archetype]]` block of an enabled mod declares, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared). A bare name is always
/// this mod's own.
pub fn archetype(name: &str) -> Result<ArchetypeId> {
    host::archetype(name)
}

/// The session's number for a declared state machine, named by its block's
/// `id` for this mod's own or `author:mod/state-machine/<id>` for another
/// mod's.
///
/// A mod's own machines arrive as the enums `declares!` mints, which resolve
/// themselves once, so this is for a machine this manifest cannot know. The
/// answer is what [`state`] numbers a state under and what
/// [`Entity::current_state_of`](crate::Entity::current_state_of)
/// reads. See [`StateMachineId`].
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The mod finds it one time in `init` and keeps it. The `id` is `Copy`.
/// ironlark::state! {
///     static LID: Option<StateMachineId> = None;
/// }
///
/// fn learn_the_lid() {
///     match resolve::state_machine("author:mod/state-machine/lid") {
///         Ok(id) => LID.set(Some(id)),
///         Err(e) => log::error!("this session names no such state machine: {e}"),
///     }
/// }
/// ```
///
/// # What refuses
///
/// A name no `[[declares.state-machine]]` block of an enabled mod declares,
/// with [`NotDeclared`](crate::ErrorKind::NotDeclared). A bare name is
/// always this mod's own.
pub fn state_machine(name: &str) -> Result<StateMachineId> {
    host::state_machine(name)
}

/// The session's number for one state of a resolved state machine, by the
/// name its block writes in `states`.
///
/// The machine is a [`StateMachineId`] from [`state_machine`], because a state
/// is named within its machine and the same name in two machines is two
/// states. The answer is what
/// [`Entity::enter_state`](crate::Entity::enter_state) takes. See
/// [`StateId`].
///
/// ```
/// use ironlark::server::prelude::*;
///
/// // The mod finds it one time in `init` and keeps it. The `id` is `Copy`.
/// ironlark::state! {
///     static OPENING: Option<StateId> = None;
/// }
///
/// fn learn_opening() {
///     let lid = match resolve::state_machine("author:mod/state-machine/lid") {
///         Ok(lid) => lid,
///         Err(e) => {
///             log::error!("this session names no such state machine: {e}");
///             return;
///         }
///     };
///     match resolve::state(lid, "opening") {
///         Ok(id) => OPENING.set(Some(id)),
///         Err(e) => log::error!("the lid has no such state: {e}"),
///     }
/// }
/// ```
///
/// # What refuses
///
/// A state the machine's block does not write, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared), the message listing
/// the states it does write. A machine id this session never gave refuses the
/// same way.
pub fn state(state_machine: StateMachineId, name: &str) -> Result<StateId> {
    host::state(state_machine, name)
}

/// The session's number for a host-published accessible component.
///
/// A component is one row of world data, and the set a mod may name is a
/// whitelist the host publishes rather than the engine's own component list.
/// So this call is the boundary of what world data a mod may touch at all.
/// Capability grows by the host publishing another row, never by a mod
/// reaching further into the world.
///
/// This is the long way round, and it is the way to a row that has no verb of
/// its own. The typed helpers on [`Entity`](crate::Entity), among them
/// [`set_label`](crate::Entity::set_label) and
/// [`set_base_color`](crate::Entity::set_base_color), resolve these
/// same rows once internally, so a mod writing a row one of them covers never
/// names the component itself. Resolve one by hand when assembling a
/// [`Field`](crate::server::Field) for a row those helpers do not cover.
///
/// Resolving a component says which row. It says nothing about which entities
/// the caller may write to. That is the ownership rule and it is taken at the
/// write, so an id in hand is not permission to use it on a body another mod
/// spawned. Resolve in `init`, keep the id in a [`State`](crate::State) cell,
/// and pair it with the [`field`](crate::server::resolve::field) ids resolved
/// under it. See [`ComponentId`].
///
/// ```
/// // This line imports `ComponentId` and `resolve`.
/// use ironlark::server::prelude::*;
///
/// // One look-up in the host for the session, and not one for each write.
/// ironlark::state! {
///     static MATERIAL: Option<ComponentId> = None;
/// }
///
/// ironlark::server::hooks!(init);
///
/// async fn init() {
///     // The host gives the row `material`. Here, a name that the host does not give causes an error.
///     match resolve::component("material") {
///         Ok(row) => MATERIAL.set(Some(row)),
///         Err(e) => log::error!("this session publishes no material row: {e}"),
///     }
/// }
/// ```
///
/// # What refuses
///
/// A name outside the published set, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared) saying it is not an
/// accessible component.
pub fn component(name: &str) -> Result<ComponentId> {
    host::component(name)
}

/// The session's number for one dotted path inside one component.
///
/// `"translation"` within `transform`, `"color"` within `material`. The
/// pairing is what is numbered. The same path under a different component is a
/// different id, and passing one to a call that names another component is
/// refused rather than written into the wrong row. Carry the answer in a
/// [`Field`](crate::server::Field) alongside the value to write.
///
/// Resolving does not prove the path exists. The id is only the session's
/// number for a string, minted the first time it is asked for, and whether the
/// world has such a field is judged when the field is first used. So a
/// misspelt path resolves happily and then refuses at the first
/// [`set_component`](crate::Entity::set_component). See [`FieldId`].
///
/// ```
/// // This line imports `ComponentId`, `FieldId` and `resolve`.
/// use ironlark::server::prelude::*;
///
/// // The row and the path in it, kept together. The number of a path is correct
/// // only in one component. In a different component, it has no meaning.
/// ironlark::state! {
///     static EMISSIVE: Option<(ComponentId, FieldId)> = None;
/// }
///
/// ironlark::server::hooks!(init);
///
/// async fn init() {
///     // The host gives the row `material`, and `emissive` is a path in it.
///     let Ok(row) = resolve::component("material") else {
///         log::error!("this session publishes no material row");
///         return;
///     };
///     match resolve::field(row, "emissive") {
///         Ok(path) => EMISSIVE.set(Some((row, path))),
///         Err(e) => log::error!("the session's path table refused: {e}"),
///     }
/// }
/// ```
///
/// # What refuses
///
/// A component id that names no accessible row, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared). Beyond that, the
/// session caps how many distinct paths it has minted. Paths come from mod
/// code, so the cap bounds what a mod minting garbage can grow the table to,
/// and meeting it answers [`TooLarge`](crate::ErrorKind::TooLarge) saying the
/// session's table is full rather than blaming this path. Resolving the
/// handful of paths a mod uses in `init` and keeping them stays under the cap
/// by construction. Resolving inside a per-tick loop is what eventually meets
/// it.
pub fn field(component: ComponentId, path: &str) -> Result<FieldId> {
    host::field(component, path)
}

/// The session's number for an enabled mod, from its full id `"author:mod"`.
///
/// The one resolve whose answer is compared rather than passed to a verb. An
/// [`observe`](crate::protocol::SignalSpec::observe) handler receives a
/// host-stamped [`SourceId`] between the context and the payload, saying which mod raised
/// the signal. The raiser never supplies it and cannot forge it, because the
/// host looks the raising mod up and stamps it.
///
/// It matters more than it looks. Raising a name is open to any mod in the
/// realm, not only the mod that declared it, so a subscriber that must obey
/// one raiser and ignore the rest has this compare and nothing else.
///
/// A mod with something to protect resolves the id it will accept once, keeps
/// it, and tests the stamped one against it. A policy as strict as "only the
/// gamemode commands me" is then one integer compare per signal instead of a
/// string match, and a mod that acts on any raiser is one that decided the act
/// is harmless whoever asked.
///
/// Resolve in `init` and keep the answer in a [`State`](crate::State) cell.
/// See [`SourceId`].
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // The SDK makes `protocol` from the `protocol.proto` file of the mod. `Opened` is
/// // the message type, and its one `option` line declares the signal.
/// ironlark::state! {
///     static ARENA: Option<SourceId> = None;
/// }
///
/// ironlark::server::hooks!(init);
///
/// async fn init() {
///     // The full name of a mod: its author, then its mod.
///     match resolve::source("author:arena") {
///         Ok(id) => ARENA.set(Some(id)),
///         Err(e) => log::error!("arena is not in this session: {e}"),
///     }
///     protocol::Opened::observe(on_open);
/// }
///
/// // The host writes `from`, and the mod that sent the signal cannot change it. One
/// // compare of two numbers tells if this mod obeys the command.
/// async fn on_open(_ctx: Context, from: SourceId, fact: protocol::Opened) {
///     if ARENA.get() != Some(from) {
///         log::warn!("not the arena's door to report: {}", fact.name);
///         return;
///     }
///     log::info!("the arena says {} opened", fact.name);
/// }
/// ```
///
/// # What refuses
///
/// A mod the session did not enable, with
/// [`NotDeclared`](crate::ErrorKind::NotDeclared). That is the honest
/// answer rather than a placeholder id, because a mod that is not here raises
/// nothing to compare against. A mod that cannot work without another one says
/// so in a `[[needs]]` block of its manifest, and an unsatisfied need refuses
/// the whole session by name rather than leaving this call to refuse once the
/// session is already running.
pub fn source(name: &str) -> Result<SourceId> {
    host::source(name)
}

/// The number of the mod that uses the SDK. [`SourceId::own`] keeps it after the first use.
pub(crate) fn own_source() -> Result<SourceId> {
    host::own_source()
}
