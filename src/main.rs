mod action;
mod game_leptos;
mod gamestate;
mod resource;

fn main() {
    leptos::mount::mount_to_body(game_leptos::Game)
}
