use shared::config::ViewerConfig;
use shared::event;
use shared::payload::FilePayload;
use yew::prelude::*;

use crate::keyboard::KeyboardEventHandler;
use crate::tauri::{convert_file_src, emit_without_args, listen};

#[function_component]
pub fn App() -> Html {
    let path = use_state_eq(String::new);

    {
        let path = path.clone();
        use_effect_with((), move |_| {
            let file_listener = listen(
                event::TauriEvent::ReceiveFile.as_ref(),
                move |payload: FilePayload| {
                    path.set(
                        convert_file_src(&payload.path, None)
                            .as_string()
                            .unwrap_or_default(),
                    );
                },
                || emit_without_args(event::TauriEvent::RequestFile.as_ref()),
            );

            move || drop(file_listener)
        });
    }
    {
        use_effect_with((), move |_| {
            let ke_handler = KeyboardEventHandler::new();
            let keyboard_listener = ke_handler.listen();

            let config_listener = listen(
                event::TauriEvent::ReceiveConfig.as_ref(),
                move |config: ViewerConfig| ke_handler.load_config(&config),
                || emit_without_args(event::TauriEvent::RequestConfig.as_ref()),
            );

            move || {
                drop(config_listener);
                drop(keyboard_listener);
            }
        });
    }

    html! { <img src={(*path).clone()} alt="" /> }
}
