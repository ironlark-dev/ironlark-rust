//! The bound that `hooks!` puts on each function of its list.

use core::future::Future;

#[doc(hidden)]
#[diagnostic::on_unimplemented(
    message = "`{Self}` does not have the inputs of its hook",
    label = "the hook is an `async fn` with the inputs `{Inputs}` and no result"
)]
pub trait HookFunction<Inputs> {
    fn start(self, inputs: Inputs) -> impl Future<Output = ()>;
}

macro_rules! hook_function {
    ($($input:ident),*) => {
        impl<F, R, $($input),*> HookFunction<($($input,)*)> for F
        where
            F: FnOnce($($input),*) -> R,
            R: Future<Output = ()>,
        {
            #[allow(non_snake_case)]
            fn start(self, ($($input,)*): ($($input,)*)) -> impl Future<Output = ()> {
                self($($input),*)
            }
        }
    };
}

hook_function!();
hook_function!(A);
hook_function!(A, B);
hook_function!(A, B, C);
hook_function!(A, B, C, D);
hook_function!(A, B, C, D, E);
