use core::future::Future;

/// One operation that the host does for the mod, for example the play of a sound.
///
/// An author does not write this trait.
///
/// This trait shows in the result type of a function that gives an operation
/// to `.await`. For example, the result type of
/// [`audio::play`](crate::server::audio::play) contains it.
///
/// To give such an operation from a function of the mod, write
/// `impl IntoFuture<Output = ..>` as the result type of the function.
///
/// ```
/// use core::future::IntoFuture;
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `protocol` is a part of this mod with `ironlark::declares!("../mod.toml")` in
/// // it. It makes `sound::Slam` from the `[[declares.sound]]` block `id = "slam"`
/// // of the manifest.
/// fn slam() -> impl IntoFuture<Output = Result<()>> {
///     audio::play(protocol::sound::Slam, SoundBus::Effects).volume(0.8)
/// }
///
/// async fn close_the_door() -> Result<()> {
///     slam().await
/// }
/// ```
///
/// Two operations from two different functions have different types. Two
/// operations from one function with inputs of different types also have
/// different types. To select one of the two operations, write `.await` in
/// each branch.
///
/// ```
/// use ironlark::server::prelude::*;
/// # mod protocol { ironlark::declares!("doctest/mod.toml"); }
/// // `protocol` is a part of this mod with `ironlark::declares!("../mod.toml")` in
/// // it. It makes `sound::Slam` and `sound::Creak` from the two `[[declares.sound]]`
/// // blocks of the manifest.
/// async fn push_the_door(force: f32) -> Result<()> {
///     if force > 0.5 {
///         audio::play(protocol::sound::Slam, SoundBus::Effects).await
///     } else {
///         audio::play(protocol::sound::Creak, SoundBus::Effects).await
///     }
/// }
/// ```
pub trait HostOperation<Input> {
    /// The value that the operation gives.
    type Output;

    /// The `Future` that gives the value.
    type Future: Future<Output = Self::Output>;

    /// Starts the operation with its inputs.
    fn start(self, input: Input) -> Self::Future;
}

impl<Input, F, Fut> HostOperation<Input> for F
where
    F: FnOnce(Input) -> Fut,
    Fut: Future,
{
    type Output = Fut::Output;
    type Future = Fut;

    fn start(self, input: Input) -> Fut {
        self(input)
    }
}
