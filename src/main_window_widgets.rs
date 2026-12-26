// Copyright (C) Pavel Grebnev 2023-2025
// Distributed under the MIT License (license terms are at http://opensource.org/licenses/MIT).

use crate::config;
use crate::keybind_editing;
use crate::main_window::*;
use crate::main_window_utils::*;
use crate::style;
use iced::advanced::image::Handle;
use iced::widget::text::LineHeight;
use iced::widget::{
    button, checkbox, container, image, pick_list, row, rule, text, text_input, tooltip, value,
    Button, Column, Space,
};
use iced::{alignment, Alignment, Element, Length, Theme};

pub(crate) const COMMAND_HELP_TEXT: &str = "This can be a relative or an absolute path to a script file, or you can use a command name directly (e.g. \"echo\").";
pub(crate) const DEFAULT_ARGUMENTS_REQUIREMENT_HELP_TEXT: &str = "Optional - arguments can be empty.\nRequired - arguments are not allowed to be empty and have to be filled in before the script can be run.\nHidden - arguments are hidden from editing (useful when they can't be changed, or when argument placeholders are used).\n";
pub(crate) const EXECUTOR_ARGUMENTS_HELP_TEXT: &str =
    "Arguments passed to the executor after the command with its arguments.";
pub(crate) const ARGUMENT_PLACEHOLDERS_HELP_TEXT: &str = "Some scripts or commands can have massive lists of arguments, you can use argument placeholders to make it easier to edit them.";
pub(crate) const RETRY_COUNT_HELP_TEXT: &str =
    "If the script fails, it will be retried this many times before failing the whole execution.";
pub(crate) const RETRY_DELAY_HELP_TEXT: &str =
    "How many seconds to wait before retrying (can be fractional).";
pub(crate) const CUSTOM_EXECUTOR_HELP_TEXT: &str = "By default, the script will be run using the shell of the operating system (e.g. cmd.exe on Windows, sh on Linux), this option allows to override this behavior to run the script using python, powershell, etc.";
pub(crate) const IGNORE_OUTPUT_HELP_TEXT: &str = "Avoid attaching to stdout/stderr of the script which is used for reading the logs. Useful in cases when you want to run a script that detaches its child when you don't want it to be blocked by io redirections.";
pub(crate) const WINDOW_STATUS_REACTIONS_HELP_TEXT: &str =
    "Allow blinking the icon in the task bar when the execution is finished.";
pub(crate) const KEEP_WINDOW_SIZE_HELP_TEXT: &str = "Disallow changing the size of the window when entering the Focus mode.\nCan be useful when used with tiled window managers.";
pub(crate) const ALLOW_EDIT_CUSTOM_TITLE_HELP_TEXT: &str = "Enables the ability to edit the secondary title of the window.\nUseful for leaving notes for yourself about the context of the execution.";
pub(crate) const SHOW_CURRENT_GIT_BRANCH_HELP_TEXT: &str = "Enables showing and tracking of the current git branch if the working directory is inside a git repository.";
pub(crate) const LOCAL_CONFIG_PATH_HELP_TEXT: &str = "Setting this option splits the config into shared and local.\nShared is supposed to be shared with other devs, e.g. added under version control.\nLocal is supposed to be excluded from version control.";

pub(crate) const PATH_TYPE_PICK_LIST: &[config::PathType] = &[
    config::PathType::WorkingDirRelative,
    config::PathType::ScripterExecutableRelative,
];

impl std::fmt::Display for config::PathType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                config::PathType::WorkingDirRelative => "Path relative to working directory",
                config::PathType::ScripterExecutableRelative =>
                    "Path relative to scripter executable",
            }
        )
    }
}

pub(crate) const ARGUMENT_REQUIREMENT_PICK_LIST: &[config::ArgumentRequirement] = &[
    config::ArgumentRequirement::Required,
    config::ArgumentRequirement::Optional,
    config::ArgumentRequirement::Hidden,
];

impl std::fmt::Display for config::ArgumentRequirement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                config::ArgumentRequirement::Required => "Required",
                config::ArgumentRequirement::Optional => "Optional",
                config::ArgumentRequirement::Hidden => "Hidden",
            }
        )
    }
}

pub(crate) const CONFIG_REACTION_TO_PREVIOUS_FAILURES_PICK_LIST:
    &[config::ReactionToPreviousFailures] = &[
    config::ReactionToPreviousFailures::SkipOnFailure,
    config::ReactionToPreviousFailures::ExecuteOnSuccessOrFailure,
    config::ReactionToPreviousFailures::ExecuteOnSuccessOrFailureTurnToSuccess,
    config::ReactionToPreviousFailures::SkipOnSuccessExecuteOnFailure,
    config::ReactionToPreviousFailures::SkipOnSuccessExecuteOnFailureTurnToSuccess,
];

impl std::fmt::Display for config::ReactionToPreviousFailures {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                config::ReactionToPreviousFailures::SkipOnFailure => "Skip on failure",
                config::ReactionToPreviousFailures::ExecuteOnSuccessOrFailure =>
                    "Execute on success or failure",
                config::ReactionToPreviousFailures::ExecuteOnSuccessOrFailureTurnToSuccess =>
                    "Execute on success or failure (turn to success)",
                config::ReactionToPreviousFailures::SkipOnSuccessExecuteOnFailure =>
                    "Skip on success, execute on failure",
                config::ReactionToPreviousFailures::SkipOnSuccessExecuteOnFailureTurnToSuccess =>
                    "Skip on success, execute on failure (turn to success)",
            }
        )
    }
}

pub fn edit_button(label: &str, message: WindowMessage) -> Button<'_, WindowMessage> {
    button(text(label).align_y(alignment::Vertical::Center).size(16))
        .padding(4)
        .on_press(message)
}

pub fn populate_quick_launch_edit_button<'a>(
    content: &mut Vec<Element<'a, WindowMessage, Theme, iced::Renderer>>,
    visual_caches: &VisualCaches,
    script_uid: &config::Guid,
) {
    content.push(rule::horizontal(SEPARATOR_HEIGHT as f32).into());
    if is_script_in_quick_launch_buttons(&visual_caches, &script_uid) {
        content.push(
            edit_button(
                "Remove from quick launch panel",
                WindowMessage::RemoveFromQuickLaunchPanel(script_uid.clone()),
            )
            .into(),
        );
    } else {
        content.push(
            edit_button(
                "Add to quick launch panel",
                WindowMessage::AddToQuickLaunchPanel(script_uid.clone()),
            )
            .into(),
        );
    }
}

pub fn populate_path_editing_content(
    hint: &str,
    path: &config::PathConfig,
    edit_content: &mut Vec<Element<'_, WindowMessage, Theme, iced::Renderer>>,
    on_path_changed: impl Fn(String) -> WindowMessage + 'static,
    on_path_type_changed: impl Fn(config::PathType) -> WindowMessage + 'static,
) {
    edit_content.push(
        text_input(hint, &path.path)
            .on_input(on_path_changed)
            .padding(5)
            .into(),
    );
    edit_content.push(
        pick_list(
            PATH_TYPE_PICK_LIST,
            Some(path.path_type),
            on_path_type_changed,
        )
        .into(),
    );
}

pub fn inline_icon_button<'a, Message>(
    icon_handle: Handle,
    message: Message,
) -> Button<'a, Message> {
    button(
        image(icon_handle)
            .width(Length::Fixed(14.0))
            .height(Length::Fixed(14.0)),
    )
    .padding(4)
    .on_press(message)
}

pub fn quick_launch_button(button_description: &QuickLaunchButton) -> Element<'_, WindowMessage> {
    tooltip(
        button(
            image(button_description.icon.clone())
                .width(Length::Fixed(22.0))
                .height(Length::Fixed(22.0)),
        )
        .style(button::secondary)
        .on_press(WindowMessage::OnQuickLaunchButtonPressed(
            button_description.script_uid.clone(),
        ))
        .padding(4),
        button_description.label.as_str(),
        tooltip::Position::Top,
    )
    .style(container::bordered_box)
    .into()
}

pub fn main_icon_button(
    icon_handle: Handle,
    label: &str,
    message: Option<WindowMessage>,
) -> Button<'_, WindowMessage> {
    let new_button = button(
        row![
            image(icon_handle)
                .width(Length::Fixed(16.0))
                .height(Length::Fixed(16.0)),
            Space::new().width(4),
            text(label).width(Length::Shrink).size(16),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Shrink)
    .padding(8);

    if let Some(message) = message {
        new_button.on_press(message)
    } else {
        new_button
    }
}

pub fn main_icon_button_string(
    icon_handle: Handle,
    label: impl ToString,
    message: Option<WindowMessage>,
) -> Button<'static, WindowMessage> {
    let new_button = button(
        row![
            image(icon_handle)
                .width(Length::Fixed(16.0))
                .height(Length::Fixed(16.0)),
            Space::new().width(4),
            value(label).width(Length::Shrink).size(16),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::Shrink)
    .padding(8);

    if let Some(message) = message {
        new_button.on_press(message)
    } else {
        new_button
    }
}

pub fn main_button(label: &str, message: Option<WindowMessage>) -> Button<'_, WindowMessage> {
    let new_button = button(row![text(label).width(Length::Shrink).size(16)])
        .width(Length::Shrink)
        .padding(8);

    if let Some(message) = message {
        new_button.on_press(message)
    } else {
        new_button
    }
}

pub fn edit_mode_button<'a>(
    icon_handle: Handle,
    message: WindowMessage,
    window_state: &WindowState,
    visual_caches: &VisualCaches,
) -> Button<'a, WindowMessage> {
    let icon = image(icon_handle)
        .width(Length::Fixed(12.0))
        .height(Length::Fixed(12.0));

    button(if window_state.is_command_key_down {
        row![
            text(format_keybind_hint(
                visual_caches,
                "Edit",
                config::AppAction::TrySwitchWindowEditMode
            ))
            .size(12)
            .line_height(LineHeight::Absolute(iced::Pixels(12.0))),
            Space::new().width(4),
            icon
        ]
        .align_y(Alignment::Center)
    } else {
        row![icon]
    })
    .style(button::secondary)
    .width(Length::Shrink)
    .padding(4)
    .on_press(message)
}

pub fn get_pane_name_from_variant(variant: &PaneVariant) -> &str {
    match variant {
        PaneVariant::ScriptList => "Scripts",
        PaneVariant::ExecutionList => "Execution",
        PaneVariant::LogOutput => "Log preview",
        PaneVariant::Parameters => "Parameters",
    }
}

pub fn get_config_error_content<'a>(
    error: &config::ConfigReadError,
    _theme: &Theme,
) -> Column<'a, WindowMessage> {
    let mut content = Vec::new();
    content.push(text("Error:").into());
    match error {
        config::ConfigReadError::FileReadError { file_path, error } => {
            content.push(
                text(format!(
                    "Failed to read file '{}'",
                    file_path.to_string_lossy()
                ))
                .into(),
            );
            content.push(text("Make sure the file has correct access rights").into());
            content.push(text(format!("Details: {}", error)).into());
            add_open_file_location_button(&mut content, file_path);
        }
        config::ConfigReadError::DataParseJsonError { file_path, error } => {
            content.push(
                text(format!(
                    "Failed to parse JSON data from file '{}'",
                    file_path.to_string_lossy()
                ))
                .into(),
            );
            content.push(
                text("If you made any manual edits to the file, make sure they are correct").into(),
            );
            content.push(text(format!("Details: {}", error)).into());
            content.push(
                button("Open file")
                    .on_press(WindowMessage::OpenWithDefaultApplication(file_path.clone()))
                    .into(),
            );
            content.push(text("If you believe this is a bug in scripter, please report it").into());
            content.push(
                button("Report bug")
                    .on_press(WindowMessage::OpenUrl(
                        "https://github.com/gameraccoon/scripter/labels/bug".to_string(),
                    ))
                    .into(),
            );
        }
        config::ConfigReadError::UpdaterUnknownVersion {
            file_path,
            version,
            latest_version,
        } => {
            content.push(
                text(format!(
                    "Unknown version of the config file '{}'",
                    file_path.to_string_lossy()
                ))
                .into(),
            );
            content.push(
                text(format!(
                    "The version of the file is '{}', latest known version is '{}'",
                    version, latest_version
                ))
                .into(),
            );
            content.push(
                text("This version of Scripter might not be compatible with the file").into(),
            );
            content.push(text("Please update Scripter to the latest version").into());
            content.push(
                button("Open releases")
                    .on_press(WindowMessage::OpenUrl(
                        "https://github.com/gameraccoon/scripter/releases".to_string(),
                    ))
                    .into(),
            );
        }
        config::ConfigReadError::UpdaterValidatorError {
            file_path,
            error,
            version,
        } => {
            content.push(
                text(format!(
                    "Version check failed on version '{}' with error: {}",
                    version, error
                ))
                .into(),
            );
            content.push(
                text("If you made any manual edits to the file, make sure they are correct").into(),
            );
            content.push(
                button("Open file")
                    .on_press(WindowMessage::OpenWithDefaultApplication(file_path.clone()))
                    .into(),
            );
            content.push(text("If you believe this is a bug in scripter, please report it").into());
            content.push(
                button("Report bug")
                    .on_press(WindowMessage::OpenUrl(
                        "https://github.com/gameraccoon/scripter/labels/bug".to_string(),
                    ))
                    .into(),
            );
        }
        config::ConfigReadError::ConfigDeserializeError { file_path, error } => {
            content.push(
                text(format!(
                    "Failed to deserialize config file '{}'",
                    file_path.to_string_lossy()
                ))
                .into(),
            );
            content.push(
                text("If you made any manual edits to the file, make sure they are correct").into(),
            );
            content.push(text(format!("Details: {}", error)).into());
            content.push(
                button("Open file")
                    .on_press(WindowMessage::OpenWithDefaultApplication(file_path.clone()))
                    .into(),
            );
            content.push(text("If you believe this is a bug in scripter, please report it").into());
            content.push(
                button("Report bug")
                    .on_press(WindowMessage::OpenUrl(
                        "https://github.com/gameraccoon/scripter/labels/bug".to_string(),
                    ))
                    .into(),
            );
        }
        config::ConfigReadError::ConfigSerializeError { error } => {
            content.push(text("Failed to serialize a config file").into());
            content.push(
                text("This is likely a bug in Scripter, please report it to the developer").into(),
            );
            content.push(text(format!("Details: {}", error)).into());
            content.push(
                button("Report bug")
                    .on_press(WindowMessage::OpenUrl(
                        "https://github.com/gameraccoon/scripter/labels/bug".to_string(),
                    ))
                    .into(),
            );
        }
        config::ConfigReadError::FileWriteError { file_path, error } => {
            content.push(
                text(format!(
                    "Failed to write to file '{}'",
                    file_path.to_string_lossy()
                ))
                .into(),
            );
            content.push(
                text("Make sure the file has correct access rights and is not read-only").into(),
            );
            content.push(text(format!("Details: {}", error)).into());
            add_open_file_location_button(&mut content, file_path);
        }
    }

    content.push(text(format!("Application version {}", env!("CARGO_PKG_VERSION"))).into());
    Column::with_children(content).spacing(10)
}

fn add_open_file_location_button(
    content: &mut Vec<Element<WindowMessage, Theme, iced::Renderer>>,
    file_path: &std::path::PathBuf,
) {
    if let Some(file_path) = file_path.parent() {
        content.push(
            button("Open file location")
                .on_press(WindowMessage::OpenWithDefaultApplication(
                    file_path.to_path_buf(),
                ))
                .into(),
        );
    }
}

pub fn format_keybind_hint(caches: &VisualCaches, hint: &str, action: config::AppAction) -> String {
    if let Some(keybind_hint) = caches
        .keybind_hints
        .get(&keybind_editing::KeybindAssociatedData::AppAction(action))
    {
        return format!("{} ({})", hint, keybind_hint);
    }
    hint.to_string()
}

pub fn populate_argument_placeholders_config_content<'a>(
    content: &mut Vec<Element<'a, WindowMessage, Theme, iced::Renderer>>,
    argument_placeholders: &Vec<config::ArgumentPlaceholder>,
    config_script_id: ConfigScriptId,
) {
    for i in 0..argument_placeholders.len() {
        let argument_placeholder = &argument_placeholders[i];
        content.push(
            row![
                text_input("Name", &argument_placeholder.name,)
                    .on_input(move |new_value| {
                        WindowMessage::EditArgumentPlaceholderName(config_script_id, i, new_value)
                    })
                    .padding(5),
                text_input("Placeholder", &argument_placeholder.placeholder,)
                    .on_input(move |new_value| {
                        WindowMessage::EditArgumentPlaceholderPlaceholder(
                            config_script_id,
                            i,
                            new_value,
                        )
                    })
                    .padding(5),
            ]
            .into(),
        );
        content.push(
            text_input("Default value", &argument_placeholder.value)
                .on_input(move |new_value| {
                    WindowMessage::EditArgumentPlaceholderValueForConfig(
                        config_script_id,
                        i,
                        new_value,
                    )
                })
                .padding(5)
                .into(),
        );
        content.push(
            text_input("Hint", &argument_placeholder.hint)
                .on_input(move |new_value| {
                    WindowMessage::EditArgumentPlaceholderHint(config_script_id, i, new_value)
                })
                .padding(5)
                .into(),
        );
        content.push(
            checkbox(argument_placeholder.is_required)
                .label("Is required")
                .on_toggle(move |val| {
                    WindowMessage::ToggleArgumentPlaceholderIsRequired(config_script_id, i, val)
                })
                .into(),
        );
        content.push(
            button("Remove Placeholder")
                .on_press(WindowMessage::RemoveArgumentPlaceholder(
                    config_script_id,
                    i,
                ))
                .into(),
        );
        if i + 1 < argument_placeholders.len() {
            content.push(rule::horizontal(1).into());
        }
    }

    content.push(
        button("+")
            .on_press(WindowMessage::AddArgumentPlaceholder(config_script_id))
            .into(),
    );
}

pub fn populate_argument_placeholders_content<'a>(
    content: &mut Vec<Element<'a, WindowMessage, Theme, iced::Renderer>>,
    argument_placeholders: &Vec<config::ArgumentPlaceholder>,
) {
    if !argument_placeholders.is_empty() {
        content.push(rule::horizontal(SEPARATOR_HEIGHT as f32).into());
    }

    for i in 0..argument_placeholders.len() {
        let argument_placeholder = &argument_placeholders[i];
        content.push(
            text(format!("{}:", argument_placeholder.name))
                .size(16)
                .align_x(alignment::Horizontal::Left)
                .into(),
        );
        content.push(
            text_input(&argument_placeholder.hint, &argument_placeholder.value)
                .on_input(move |new_value| {
                    WindowMessage::EditArgumentPlaceholderValueForScriptExecution(i, new_value)
                })
                .padding(5)
                .style(
                    if argument_placeholder.is_required && argument_placeholder.value.is_empty() {
                        style::invalid_text_input_style
                    } else {
                        text_input::default
                    },
                )
                .into(),
        );
    }
}

pub(crate) fn drop_marker<'a>(
    insert_position_index: Option<usize>,
    element_height: f32,
) -> Column<'a, WindowMessage> {
    const MARKER_WIDTH: u16 = 3;
    const MARKER_OFFSET_Y: f32 = -(MARKER_WIDTH as f32);
    const MARKER_OFFSET_X: f32 = 10.0;

    if let Some(insert_position_index) = insert_position_index {
        iced::widget::column![
            Space::new().height(element_height * insert_position_index as f32 + MARKER_OFFSET_Y),
            row![
                Space::new().width(MARKER_OFFSET_X),
                rule::horizontal(MARKER_WIDTH as f32).style(|theme: &Theme| {
                    let color = theme.extended_palette().secondary.strong.text;
                    iced::widget::rule::Style {
                        color,
                        radius: Default::default(),
                        fill_mode: iced::widget::rule::FillMode::Full,
                        snap: true,
                    }
                }),
                Space::new().width(Length::FillPortion(5)),
            ]
        ]
    } else {
        iced::widget::column![]
    }
}

pub(crate) fn populate_string_vec_edit_content<'a>(
    content: &mut Vec<Element<'a, WindowMessage, Theme, iced::Renderer>>,
    values: &Vec<String>,
    change_fn: impl Fn(usize, String) -> WindowMessage + 'static + Copy,
) {
    let values_len = values.len();
    content.push(
        row(values
            .iter()
            .chain(std::iter::once::<&String>(&String::new()))
            .enumerate()
            .map(|(idx, line)| {
                text_input(if idx == values_len { "+" } else { "" }, &line)
                    .on_input(move |new_value| change_fn(idx, new_value))
                    .padding(5)
                    .into()
            }))
        .into(),
    );
}

pub fn help_icon(
    help_text: &'static str,
    visual_caches: &VisualCaches,
    theme: &Theme,
) -> Element<'static, WindowMessage, Theme, iced::Renderer> {
    tooltip(
        image(
            &visual_caches
                .icons
                .get_theme_for_color(theme.extended_palette().secondary.base.text)
                .help,
        )
        .height(Length::Fixed(12.0))
        .width(Length::Fixed(12.0)),
        help_text,
        tooltip::Position::FollowCursor,
    )
    .style(container::bordered_box)
    .into()
}
