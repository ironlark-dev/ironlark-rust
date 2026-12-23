use core::future::{Future, IntoFuture};
use core::pin::{Pin, pin};
use core::task::{Context, Poll, Waker};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::{Cell, RefCell};

use crate::Entity;
use crate::declared_component::ComponentFields;
use crate::engine::{self, transform};
use crate::entity_states::verbs::entities_in_states_of;
use crate::error::{Error, Result};
use crate::ids::{
    AnimationId, ArchetypeId, ComponentId, FieldId, ModelId, SoundId, SourceId, StateId,
    StateMachineId,
};
use crate::math::{Quat, Vec3};
use crate::protocol::StateMachine;
use crate::server::entity::Field;
use crate::server::shape::Shape;
use crate::server::spatial::{self, IntersectionsInput, RaycastInput};
use crate::server::{AtEnd, SpawnPoint, Value};
use crate::shared::audio::{self, SoundBus};

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct Counting;

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = ALLOCATIONS.try_with(|count| count.set(count.get() + 1));
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

fn allocations() -> usize {
    ALLOCATIONS.with(Cell::get)
}

pub(crate) struct Counted<T> {
    pub(crate) output: T,
    pub(crate) allocations: usize,
}

pub(crate) fn run_counted<F: Future>(start: impl FnOnce() -> F) -> Counted<F::Output> {
    let mut context = Context::from_waker(Waker::noop());
    let before = allocations();
    let mut future = pin!(start());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return Counted {
                output,
                allocations: allocations() - before,
            };
        }
    }
}

enum Turn {
    First,
    Second,
}

pub(crate) struct PendingOnce {
    turn: Turn,
}

impl Future for PendingOnce {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        match self.turn {
            Turn::First => {
                self.turn = Turn::Second;
                context.waker().wake_by_ref();
                Poll::Pending
            }
            Turn::Second => Poll::Ready(()),
        }
    }
}

pub(crate) async fn record_then_answer<I, T>(slot: &RefCell<Option<I>>, input: I, answer: T) -> T {
    slot.replace(Some(input));
    PendingOnce { turn: Turn::First }.await;
    answer
}

struct Counts {
    sdk: usize,
    host: usize,
}

fn refusal<T>(answer: &Result<T>) -> Option<&str> {
    answer.as_ref().err().map(Error::message)
}

fn counts<T, U, S, H>(sdk: impl Fn() -> S, host: impl FnOnce() -> H) -> Counts
where
    S: Future<Output = Result<T>>,
    H: Future<Output = Result<U>>,
{
    // This first call stores each name and gets the memory for the list of plays.
    run_counted(&sdk);
    let by_sdk = run_counted(sdk);
    let by_host = run_counted(host);
    assert_eq!(refusal(&by_sdk.output), refusal(&by_host.output));
    Counts {
        sdk: by_sdk.allocations,
        host: by_host.allocations,
    }
}

crate::__declared_state_machine!(Lid, "lid", [Closed = "closed", Open = "open"]);

const AT: SpawnPoint = SpawnPoint {
    position: Vec3::new(1.0, 2.0, 3.0),
    yaw: 0.5,
};

#[test]
fn each_operation_makes_only_the_allocations_of_the_host() {
    assert_eq!(
        run_counted(|| Box::pin(core::future::ready(7))).allocations,
        1
    );
    let moved = Vec3::new(1.0, 2.0, 3.0);
    let near: &[Entity] = &[Entity::new(4), Entity::new(5)];
    let rows = [
        (
            "set_component",
            counts(
                || async {
                    Entity::new(1)
                        .set_component(engine::Transform)
                        .translation(moved)
                        .await
                },
                || async move {
                    let component = transform::Fields::component()?;
                    let translation = Field {
                        field: FieldId::new(transform::Fields::field_ids()?[0]),
                        value: Value::Vec3(moved),
                    };
                    crate::host::entity::set_component(Entity::new(1), component, [translation])
                        .await
                },
            ),
        ),
        (
            "set_component_by_id",
            counts(
                || async {
                    Entity::new(1)
                        .set_component_by_id(ComponentId::new(2))
                        .field(FieldId::new(3), 1.0)
                        .await
                },
                || async {
                    let fields = Vec::from([Field {
                        field: FieldId::new(3),
                        value: Value::Number(1.0),
                    }]);
                    crate::host::entity::set_component(Entity::new(1), ComponentId::new(2), fields)
                        .await
                },
            ),
        ),
        (
            "entities_in_states_of",
            counts(
                || async { entities_in_states_of(StateMachineId::new(1), [StateId::new(2)]).await },
                || async {
                    let states = Vec::from([StateId::new(2)]);
                    crate::host::entity_states::in_states::<StateId, ()>(
                        StateMachineId::new(1),
                        &states,
                        None,
                        None,
                    )
                    .await
                },
            ),
        ),
        (
            "state_row",
            counts(
                || async { Entity::new(3).state_row::<Lid>().await },
                || async {
                    let lid = Lid::resolved()?;
                    crate::host::entity_states::state_row::<Lid, ()>(Entity::new(3), lid, None)
                        .await
                },
            ),
        ),
        (
            "intersections",
            counts(
                || async move {
                    spatial::intersections(Shape::Sphere(1.0), AT.position, Quat::IDENTITY)
                        .exclude(near)
                        .await
                },
                || async move {
                    crate::host::spatial::intersections(IntersectionsInput {
                        shape: Shape::Sphere(1.0),
                        at: AT.position,
                        rotation: Quat::IDENTITY,
                        exclude: Some(near.to_vec()),
                    })
                    .await
                },
            ),
        ),
        (
            "raycast",
            counts(
                || async move {
                    spatial::raycast(AT.position, Vec3::new(0.0, -1.0, 0.0), 10.0)
                        .exclude(near)
                        .await
                },
                || async move {
                    crate::host::spatial::raycast(RaycastInput {
                        origin: AT.position,
                        direction: Vec3::new(0.0, -1.0, 0.0),
                        max_distance: 10.0,
                        exclude: Some(near.to_vec()),
                    })
                    .await
                },
            ),
        ),
        (
            "audio::play",
            counts(
                || async {
                    audio::play(SoundId::new(1), SoundBus::Effects)
                        .volume(0.5)
                        .await
                },
                || async {
                    crate::host::audio::play(SoundId::new(1), SoundBus::Effects, Some(0.5)).await
                },
            ),
        ),
        (
            "spawn",
            counts(
                || async {
                    Entity::spawn(ArchetypeId::new(1), AT)
                        .model(ModelId::new(2))
                        .id("door")
                        .await
                },
                || async {
                    crate::host::entity::spawn(
                        ArchetypeId::new(1),
                        Some(ModelId::new(2)),
                        Some("door"),
                        AT,
                    )
                    .await
                },
            ),
        ),
        (
            "play_animation",
            counts(
                || async {
                    Entity::new(1)
                        .play_animation(AnimationId::new(3), AtEnd::Loop)
                        .until([StateId::new(4)])
                        .await
                },
                || async {
                    let animations = Vec::from([AnimationId::new(3)]);
                    let until = Vec::from([StateId::new(4)]);
                    SourceId::own()?;
                    crate::host::entity::play_animation(
                        Entity::new(1),
                        &animations,
                        AtEnd::Loop,
                        until,
                    )
                    .await
                },
            ),
        ),
    ];
    for (operation, counts) in rows {
        assert_eq!(counts.sdk, counts.host, "{operation}");
    }
}

#[test]
fn the_future_of_each_operation_stays_under_two_kilobytes() {
    let sizes = [
        (
            "set_component",
            size_of_val(
                &Entity::new(1)
                    .set_component(engine::Transform)
                    .into_future(),
            ),
        ),
        (
            "set_component_by_id",
            size_of_val(
                &Entity::new(1)
                    .set_component_by_id(ComponentId::new(2))
                    .into_future(),
            ),
        ),
        (
            "entities_in_states_of",
            size_of_val(
                &entities_in_states_of(StateMachineId::new(1), [StateId::new(2)]).into_future(),
            ),
        ),
        (
            "state_row",
            size_of_val(&Entity::new(3).state_row::<Lid>().into_future()),
        ),
        (
            "intersections",
            size_of_val(
                &spatial::intersections(Shape::Sphere(1.0), AT.position, Quat::IDENTITY)
                    .into_future(),
            ),
        ),
        (
            "raycast",
            size_of_val(&spatial::raycast(AT.position, AT.position, 10.0).into_future()),
        ),
        (
            "audio::play",
            size_of_val(&audio::play(SoundId::new(1), SoundBus::Effects).into_future()),
        ),
        (
            "spawn",
            size_of_val(
                &Entity::spawn(ArchetypeId::new(1), AT)
                    .id("door")
                    .into_future(),
            ),
        ),
        (
            "play_animation",
            size_of_val(
                &Entity::new(1)
                    .play_animation(AnimationId::new(3), AtEnd::Loop)
                    .into_future(),
            ),
        ),
    ];
    for (operation, size) in sizes {
        assert!(size <= 2048, "{operation}: {size} bytes");
    }
}
