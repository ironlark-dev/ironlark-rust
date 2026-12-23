//! The per-session compact ids: one macro, one table for each kind a session numbers.

use core::fmt;

macro_rules! compact_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        /// It hands out no number, so nothing can fill a schema field with it.
        /// A compact id is one session's own numbering, and it would mean
        /// something else in the next one.
        #[derive(Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $name(pub(crate) u32);

        impl $name {
            /// The id as the session numbered it, for a test or a fixture. A
            /// mod receives these rather than inventing them, and a number
            /// invented here is refused by a session that never minted it.
            // `SignalId` and `RequestId` are only for the SDK, which possibly does not use `new`.
            #[allow(dead_code)]
            pub const fn new(value: u32) -> Self {
                Self(value)
            }

            #[allow(dead_code)]
            pub(crate) const fn number(self) -> u32 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl fmt::Debug for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}({})", stringify!($name), self.0)
            }
        }
    };
}

compact_id!(
    /// The number that the session gives a declared signal. Only the SDK uses it: a mod
    /// gives the message type, and the SDK finds the number from its `NAME`.
    SignalId
);
compact_id!(
    /// The number that the session gives a declared request. Only the SDK uses it: a mod
    /// gives the message type, and the SDK finds the number from its `NAME`.
    RequestId
);
compact_id!(
    /// The session's number for a declared hook: one entry point into a mod,
    /// engine-invoked or author-defined.
    ///
    /// One concept covers both. The engine's own hooks have a predefined
    /// invocation — an arrival, a tick, an interaction — and an author's hooks
    /// are declared with the rule that invokes them, of which an input binding
    /// is the first. The id is how the host names the one it is dispatching.
    ///
    /// It arrives; it is never resolved. The declarations mint it, so a hook is
    /// the one declared kind [`resolve`](crate::server::resolve) has no
    /// function for, and a mod cannot ask for a hook's number by name. What
    /// carries it is the dispatch: the host names the hook it is invoking, and
    /// the generated dispatch table enters the author's own function.
    ///
    /// Which key raises an author hook is the host's business and reaches no
    /// mod. A manifest states default bindings, the player rebinds whatever
    /// they like, and the handler is entered with the edge that crossed rather
    /// than with a keycode.
    ///
    /// A hook's number belongs to the hook table alone, so this integer and the
    /// number of a signal can be equal and mean unrelated things.
    ///
    /// ```
    /// // It comes from the top of the SDK, because a hook is not for the server or the client only. It has `Display`.
    /// use ironlark::HookId;
    ///
    /// // The host selects the number of a hook. Thus a test writes one, and does not
    /// // find it. In a session, a mod cannot make one.
    /// let hook = HookId::new(3);
    /// assert_eq!(hook.to_string(), "3");
    /// ```
    HookId
);
compact_id!(
    /// The session's number for a declared sound, and the one compact id a mod
    /// does hold.
    ///
    /// Most mods never see one. [`declares!`](crate::declares) mints an item
    /// for every name under the manifest's `sounds`, and
    /// [`audio::play`](crate::server::audio::play) takes that item and resolves
    /// it once behind its own cell, so a mod playing a sound it ships itself
    /// holds nothing. What is left for this type is a name the manifest cannot
    /// state at compile time, one settled at run time or another mod's sound
    /// written in full as `"author:mod/sound/name"`.
    ///
    /// That is what [`server::resolve::sound`](crate::server::resolve::sound)
    /// and [`client::resolve::sound`](crate::client::resolve::sound) mint, and
    /// the id they answer is taken by a play wherever the declared item would
    /// be. Resolution refuses with
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) when nobody
    /// declares the name, and it refuses at that moment rather than leaving a
    /// silent gap where the sound should have been.
    ///
    /// Resolve once and keep the answer in a [`State`](crate::State) cell. The
    /// id is `Copy` and a resolve is a crossing into the host, so one inside a
    /// per-press or per-tick path pays for a lookup nothing about the session
    /// made necessary.
    ///
    /// It is not the sound's data and it is not a playing sound. Nothing here
    /// stops, moves or follows anything. A play is one shot, and the id is only
    /// what says which shot.
    ///
    /// ```
    /// // This line imports `SoundId`, `SoundBus`, `audio` and `resolve`.
    /// use ironlark::server::prelude::*;
    ///
    /// // The mod finds it one time and keeps it for the session. The `id` is `Copy`,
    /// // and each look-up goes into the host.
    /// ironlark::state! {
    ///     static ALARM: Option<SoundId> = None;
    /// }
    ///
    /// async fn sound_the_alarm() {
    ///     // The mod knows this name only when it operates. No item has the name. Thus
    ///     // the name comes as text, and here it becomes this `id`.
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
    SoundId
);
compact_id!(
    /// The session's number for a declared model, from the `id` its
    /// `[[declares.model]]` block gives it.
    ///
    /// [`resolve::model`](crate::server::resolve::model) answers one,
    /// [`Entity::current_model`](crate::Entity::current_model) answers
    /// the one a body shows, and
    /// [`Entity::show_model`](crate::Entity::show_model) takes it
    /// wherever the item `declares!` mints would go. An item compares equal to
    /// the id it resolves to, so a mod tells which model a body shows without
    /// keeping a copy of its own.
    ///
    /// ```
    /// // This line imports `ModelId`, `Entity`, `ShownModel`, `Result` and `resolve`.
    /// use ironlark::server::prelude::*;
    ///
    /// // The model of a different mod, with its full name. The mod finds it one time.
    /// ironlark::state! {
    ///     static HAT: Option<ModelId> = None;
    /// }
    ///
    /// async fn wear_the_hat(body: &Entity) -> Result<ShownModel> {
    ///     let id = match HAT.get() {
    ///         Some(id) => id,
    ///         None => {
    ///             let id = resolve::model("author:mod/model/hat")?;
    ///             HAT.set(Some(id));
    ///             id
    ///         }
    ///     };
    ///     body.show_model(id).await
    /// }
    /// ```
    ModelId
);
compact_id!(
    /// The session's number for a rig-spec: a skeleton standard a mod declares,
    /// or the own skeleton of one model file, which no other file shares.
    ///
    /// It is the [`id`](crate::RigSpec::id) of a [`RigSpec`](crate::RigSpec)
    /// and the [`rig_spec`](crate::Model::rig_spec) every
    /// [`Model`](crate::Model) carries. Two models with an equal one fit the
    /// same bodies, so matching models to a body is comparing two of these.
    /// The number is this peer's own and lives for the session; the rig-spec's
    /// name, where it has one, is what is the same on every peer.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // All models that agree with the rig of `worn`. The list includes `worn`.
    /// fn fitting(models: &[Model], worn: ModelId) -> Vec<ModelId> {
    ///     let Some(rig_spec) = models.iter().find(|model| model.id == worn).map(|model| model.rig_spec) else {
    ///         return Vec::new();
    ///     };
    ///     models.iter().filter(|model| model.rig_spec == rig_spec).map(|model| model.id).collect()
    /// }
    /// ```
    RigSpecId
);
compact_id!(
    /// The session's number for a declared animation, from the `id` of its
    /// `[[declares.animation]]` block.
    ///
    /// [`resolve::animation`](crate::server::resolve::animation) answers one,
    /// and [`Entity::play_animation`](crate::Entity::play_animation)
    /// takes it wherever an animation `declares!` mints would go. In a list for
    /// [`Entity::play_animation_blend`](crate::Entity::play_animation_blend)
    /// it converts into an [`Animation`](crate::protocol::Animation).
    ///
    /// ```
    /// // This line imports `AnimationId`, `Entity`, `AtEnd`, `PlayedAnimation` and `resolve`.
    /// use ironlark::server::prelude::*;
    ///
    /// // The animation of a different mod, with its full name. The mod finds it one time.
    /// ironlark::state! {
    ///     static WAVE: Option<AnimationId> = None;
    /// }
    ///
    /// async fn wave(body: &Entity) -> Result<PlayedAnimation> {
    ///     let id = match WAVE.get() {
    ///         Some(id) => id,
    ///         None => {
    ///             let id = resolve::animation("author:mod/animation/wave")?;
    ///             WAVE.set(Some(id));
    ///             id
    ///         }
    ///     };
    ///     body.play_animation(id, AtEnd::Finish).await
    /// }
    /// ```
    AnimationId
);
compact_id!(
    /// The session's number for a declared state machine, from the `id` of its
    /// `[[declares.state-machine]]` block.
    ///
    /// [`resolve::state_machine`](crate::server::resolve::state_machine)
    /// answers one. [`resolve::state`](crate::server::resolve::state) takes it
    /// to number one of the machine's states, and
    /// [`Entity::current_state_of`](crate::Entity::current_state_of)
    /// takes it to read the state an entity's machine is in. A mod's own
    /// machines arrive as the enums `declares!` mints, which resolve
    /// themselves once, so an id in hand is how a mod reads a machine another
    /// mod declares.
    ///
    /// ```
    /// // This line imports `StateMachineId`, `StateId`, `Entity`, `Result` and `resolve`.
    /// use ironlark::server::prelude::*;
    ///
    /// // The machine of a different mod and its state `open`, with their full names.
    /// // The mod finds them one time.
    /// #[derive(Clone, Copy)]
    /// struct Lid {
    ///     machine: StateMachineId,
    ///     open: StateId,
    /// }
    ///
    /// ironlark::state! {
    ///     static LID: Option<Lid> = None;
    /// }
    ///
    /// async fn is_open(chest: &Entity) -> Result<bool> {
    ///     let lid = match LID.get() {
    ///         Some(lid) => lid,
    ///         None => {
    ///             let machine = resolve::state_machine("author:mod/state-machine/lid")?;
    ///             let open = resolve::state(machine, "open")?;
    ///             let lid = Lid { machine, open };
    ///             LID.set(Some(lid));
    ///             lid
    ///         }
    ///     };
    ///     let current = chest.current_state_of(lid.machine).await?;
    ///     Ok(current == Some(lid.open))
    /// }
    /// ```
    StateMachineId
);
compact_id!(
    /// The session's number for one state of a declared state machine. The
    /// session numbers every state of every machine once, so no state id of one
    /// machine equals a state id of another.
    ///
    /// [`resolve::state`](crate::server::resolve::state) answers one.
    /// [`Entity::enter_state`](crate::Entity::enter_state) takes it
    /// and answers the state the machine left as another, and
    /// [`Entity::current_state_of`](crate::Entity::current_state_of)
    /// answers one. A mod's own machines arrive as the enums `declares!` mints,
    /// whose variants those verbs take and answer instead, so an id in hand is
    /// how a mod moves a machine another mod declares.
    ///
    /// ```
    /// // This line imports `StateId`, `Entity`, `Result` and `resolve`.
    /// use ironlark::server::prelude::*;
    ///
    /// // A state of the machine of a different mod, with its full name. The mod finds it one time.
    /// ironlark::state! {
    ///     static OPENING: Option<StateId> = None;
    /// }
    ///
    /// async fn open(chest: &Entity) -> Result<StateId> {
    ///     let opening = match OPENING.get() {
    ///         Some(id) => id,
    ///         None => {
    ///             let lid = resolve::state_machine("author:mod/state-machine/lid")?;
    ///             let id = resolve::state(lid, "opening")?;
    ///             OPENING.set(Some(id));
    ///             id
    ///         }
    ///     };
    ///     // Gives the state that `chest` went out of, or `opening` if `chest` was in it.
    ///     chest.enter_state(opening).await
    /// }
    /// ```
    StateId
);
compact_id!(
    /// The session's number for a declared archetype, from the `id` its
    /// `[[declares.archetype]]` block gives it.
    ///
    /// [`resolve::archetype`](crate::server::resolve::archetype) answers one,
    /// and [`Entity::spawn`](crate::Entity::spawn) takes it wherever
    /// the item `declares!` mints would go. A mod's own archetypes arrive as
    /// those items, so an id in hand is how a mod spawns an archetype another
    /// mod declares.
    ///
    /// ```
    /// // This line imports `ArchetypeId`, `Entity`, `SpawnPoint`, `Result` and `resolve`.
    /// use ironlark::server::prelude::*;
    ///
    /// // The archetype of a different mod, with its full name. The mod finds it one time.
    /// ironlark::state! {
    ///     static CRATE: Option<ArchetypeId> = None;
    /// }
    ///
    /// async fn drop_a_crate(at: SpawnPoint) -> Result<Entity> {
    ///     let id = match CRATE.get() {
    ///         Some(id) => id,
    ///         None => {
    ///             let id = resolve::archetype("author:mod/archetype/crate")?;
    ///             CRATE.set(Some(id));
    ///             id
    ///         }
    ///     };
    ///     Entity::spawn(id, at).await
    /// }
    /// ```
    ArchetypeId
);
compact_id!(
    /// One row of world data a mod may read and write, resolved by name with
    /// [`resolve::component`](crate::server::resolve::component) and passed to
    /// [`Entity::get_component`](crate::Entity::get_component) and
    /// [`Entity::set_component`](crate::Entity::set_component) as the
    /// row to touch.
    ///
    /// The names a mod may resolve are a whitelist the host publishes, not the
    /// engine's component list, and anything outside it refuses with
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) saying it is not an
    /// accessible component. Capability grows by publishing another row, never
    /// by a mod reaching further into the world.
    ///
    /// The typed shortcuts on [`Entity`](crate::Entity), among them
    /// [`set_label`](crate::Entity::set_label) and
    /// [`set_base_color`](crate::Entity::set_base_color), resolve these
    /// same rows once and are the easier way to reach a row that already has a
    /// verb. This type is what those shortcuts carry underneath.
    ///
    /// Resolving a component says which row. It says nothing about which
    /// entities the caller may touch. That answer belongs to the ownership rule
    /// and is taken at the write, so a component id in hand is not permission
    /// to use it on a body somebody else spawned.
    ///
    /// ```
    /// // This line imports `ComponentId` and `resolve`.
    /// use ironlark::server::prelude::*;
    ///
    /// ironlark::state! {
    ///     static MATERIAL: Option<ComponentId> = None;
    /// }
    ///
    /// ironlark::server::hooks!(init);
    ///
    /// async fn init() {
    ///     // The host gives the row `material`. The `id` is `Copy`, and it is correct for
    ///     // all of the session.
    ///     match resolve::component("material") {
    ///         Ok(row) => MATERIAL.set(Some(row)),
    ///         Err(e) => log::error!("no material row this session: {e}"),
    ///     }
    /// }
    /// ```
    ComponentId
);
compact_id!(
    /// The number of one field in one component, for example `"translation"` in `transform`, or
    /// `"color"` in `material`. [`resolve::field`](crate::server::resolve::field) gives it. The functions by number use it:
    /// [`set_component_by_id`](crate::Entity::set_component_by_id) and
    /// [`get_component_by_id`](crate::Entity::get_component_by_id).
    ///
    /// It belongs to the [`ComponentId`] it was resolved under, and that
    /// pairing is checked on every read and every write. The same path under a
    /// different component is a different id, and using one under a component
    /// it was not resolved against refuses and says so, rather than writing
    /// into the wrong row.
    ///
    /// The session gives a number to each text that a mod gives to it, and it does not examine the
    /// world. Thus a field name that is not correct gets a number, and the first
    /// [`set_component_by_id`](crate::Entity::set_component_by_id) with it gives an error. Get
    /// the numbers in `init` and keep them. The session has a limit for the number of field
    /// names of one mod.
    ///
    /// ```
    /// // This line imports `Context`, `Player`, `Entity`, `Vec3`,
    /// // `ComponentId`, `FieldId` and `resolve`.
    /// use ironlark::server::prelude::*;
    ///
    /// // The number of a field is correct only in one component. Thus the mod keeps the two
    /// // numbers together.
    /// ironlark::state! {
    ///     static GLOW: Option<(ComponentId, FieldId)> = None;
    /// }
    ///
    /// ironlark::server::hooks!(init, on_interact);
    ///
    /// async fn init() {
    ///     // The mod `acme:lamps` declares the component `bulb` with the field `glow`.
    ///     let Ok(bulb) = resolve::component("acme:lamps/component/bulb") else {
    ///         return;
    ///     };
    ///     if let Ok(glow) = resolve::field(bulb, "glow") {
    ///         GLOW.set(Some((bulb, glow)));
    ///     }
    /// }
    ///
    /// async fn on_interact(
    ///     _ctx: Context,
    ///     _player: Player,
    ///     target: Entity,
    ///     _hit_point: Vec3,
    ///     _distance: f32,
    /// ) {
    ///     let Some((bulb, glow)) = GLOW.get() else {
    ///         return;
    ///     };
    ///     if let Err(e) = target.set_component_by_id(bulb).field(glow, 0.1).await {
    ///         log::warn!("the door did not dim: {e}");
    ///     }
    /// }
    /// ```
    FieldId
);
compact_id!(
    /// An enabled mod, as the host's stamp on where a signal came from.
    ///
    /// It arrives rather than being asked for. An [`observe`] handler
    /// receives it between the context and the payload, and
    /// [`Cause::Mod`](crate::Cause::Mod) carries it for an event another mod
    /// caused. The raiser never supplies it, because the host looks up the
    /// raising mod's own id and stamps it, so it cannot be forged by putting a
    /// different name in the payload.
    ///
    /// What a mod does with it is compare. Resolve the full id of the mod whose
    /// signals it will act on, `"author:mod"`, with
    /// [`resolve::source`](crate::server::resolve::source), keep the answer in
    /// a [`State`](crate::State) cell, and test the stamped id against it. A
    /// policy as strict as "only the gamemode tells me to do this" is then one
    /// integer compare per signal instead of a string match. Resolving a mod
    /// the session did not enable refuses with
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared), which is the
    /// honest answer, because a mod that is not here sends nothing to compare
    /// against.
    ///
    /// A mod that takes the stamp, logs it and acts whoever sent it has decided
    /// the act is harmless. The compare is what it adds the day the act is not.
    ///
    /// [`SourceId::own`] gives the number of this mod, with no name in the code.
    ///
    /// It names the mod, not the machine, not the participant and not the
    /// event. [`Cause::Player`](crate::Cause::Player) says who among the players
    /// caused something, and [`Context::id`](crate::Context::id) says which
    /// event this is.
    ///
    /// [`observe`]: crate::protocol::SignalSpec::observe
    ///
    /// ```
    /// // This line imports `Context`, `SourceId`, `SignalSpec` and
    /// // `resolve`. The SDK makes `protocol` from the `protocol.proto` file of the mod.
    /// // `Opened` is the message type, and its one `option` line declares the signal.
    /// use ironlark::server::prelude::*;
    /// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
    ///
    /// ironlark::state! {
    ///     static ARENA: Option<SourceId> = None;
    /// }
    ///
    /// ironlark::server::hooks!(init);
    ///
    /// async fn init() {
    ///     if let Ok(id) = resolve::source("author:arena") {
    ///         ARENA.set(Some(id));
    ///     }
    ///     protocol::Opened::observe(on_open);
    /// }
    ///
    /// // The host writes `from`. The mod that sends the signal cannot change it. The check
    /// // is one compare of two numbers.
    /// async fn on_open(_ctx: Context, from: SourceId, fact: protocol::Opened) {
    ///     if ARENA.get() != Some(from) {
    ///         return;
    ///     }
    ///     log::info!("the arena says {} opened", fact.name);
    /// }
    /// ```
    SourceId
);

impl SourceId {
    /// The number of this mod: the mod that uses this function.
    ///
    /// The host gives the number at the first use, and the SDK keeps it for the session.
    /// Thus a second use does not go into the host. The number is the same as the number
    /// that [`resolve::source`](crate::server::resolve::source) gives for the full name of
    /// this mod. Thus a mod does not write its name in its code.
    ///
    /// A mod compares it with the `shown_by` of a model on a body, the `declared_by` of a
    /// [`Model`](crate::Model), and the `from` of a signal.
    ///
    /// ```
    /// use ironlark::server::prelude::*;
    ///
    /// // The model that this mod shows on the lamp. Each model on a body has the
    /// // `SourceId` of the mod that shows it in `shown_by`.
    /// async fn model_this_mod_shows(lamp: Entity) -> Result<Option<ModelId>> {
    ///     let this_mod = SourceId::own()?;
    ///     let models = lamp.models().await?;
    ///     let shown = models.shown.iter().find(|shown| shown.shown_by == this_mod);
    ///     Ok(shown.map(|shown| shown.model))
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// [`NotDeclared`](crate::ErrorKind::NotDeclared) when the session gave this mod no
    /// number. In a `cargo test`, the SDK gives a number that the name of a different mod
    /// does not get.
    pub fn own() -> crate::error::Result<SourceId> {
        crate::protocol::resolved::own_source()
    }
}
