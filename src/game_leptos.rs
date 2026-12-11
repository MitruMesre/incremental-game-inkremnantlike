use leptos::prelude::*;

use crate::gamestate::GameState;

#[component]
pub fn game() -> impl IntoView {
    let (gamestate, set_gamestate) = signal(GameState::new());
    let resources_to_display = move || gamestate.with(|gs| gs.resources_display());
    let actions_to_display = move || gamestate.with(|gs| gs.actions_display());
    set_interval(
        move || set_gamestate.update(|gs| gs.tick()),
        std::time::Duration::from_secs(1),
    );
    view! {
        <For // RESOURCES
            each=resources_to_display
            key=|(resource, display)| (resource.clone(), display.clone())
            children=move |(_resource, display)| {
                view! { <p>{ display }</p> }
            }
        />
        <For // ACTIONS
            each=actions_to_display
            key=|(action, display)| (action.clone(), display.clone())
            children=move |(action, display)| {
                let button_color = move || {
                    let(r, g, b)=  gamestate.with(|gs| {
                        gs.action_state(&action).color()
                    });
                    format!("rgb({r}, {g}, {b})")
                };
                view! {
                    <button
                        style:background-color=button_color
                        on:click=move |_| set_gamestate.update(|gs| gs.click(&action))
                    >
                        <span>{ display }</span>
                    </button>
                }
            }
        />
    }
}
