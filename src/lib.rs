use core::fmt;
use std::io::stdout;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{collections::HashMap, sync::Arc, sync::Condvar, sync::Mutex};
use std::{fs, thread};

pub mod db;
pub mod emoji;
pub mod ui;
pub mod vim;

use db::DatabaseHandler;
use arboard::Clipboard;
use directories::ProjectDirs;
use log::{debug, error, info, trace};
use open;
use notify_rust::Notification;
use ratatui::crossterm::ExecutableCommand;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::crossterm::terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode};
use ratatui::layout::Rect;
use ratatui::widgets::{Block, ListState};
use ratatui_image::picker::{Picker, ProtocolType};
use ratatui_image::protocol::StatefulProtocol;
use ratatui_image::{Resize, ResizeEncodeRender};
use ratatui_textarea::TextArea;
use ui::message_list::MessageListState;
use ui::message_list::{IMAGE_HEIGHT, IMAGE_WIDTH};
use vim::Vim;
use whatsrust as wr;

use crate::ui::text_input::TextInput;

fn detect_file_kind(path: &str) -> wr::FileKind {
    let ext = std::path::Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase());
    match ext.as_deref() {
        Some("jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp") => wr::FileKind::Image,
        Some("mp4" | "mov" | "avi" | "mkv" | "webm") => wr::FileKind::Video,
        Some("mp3" | "ogg" | "wav" | "flac" | "aac") => wr::FileKind::Audio,
        _ => wr::FileKind::Document,
    }
}

pub fn get_contact_name(contact: &wr::Contact) -> Option<Arc<str>> {
    if !contact.full_name.is_empty() {
        Some(contact.full_name.clone())
    } else if !contact.first_name.is_empty() {
        Some(contact.first_name.clone())
    } else if !contact.push_name.is_empty() {
        Some(format!("~ {}", contact.push_name).into())
    } else if !contact.business_name.is_empty() {
        Some(format!("+ {}", contact.business_name.clone()).into())
    } else {
        None
    }
}

pub struct Config {
    pub file_picker_command: Option<String>,
    pub auto_load_images: bool,
    pub auto_load_videos: bool,
    pub auto_load_documents: bool,
    pub auto_load_audio: bool,
    pub notify_broadcasts: bool,
}

fn load_config() -> Config {
    let mut cmd = None;
    let mut auto_load_images = false;
    let mut auto_load_videos = false;
    let mut auto_load_documents = false;
    let mut auto_load_audio = false;
    let mut notify_broadcasts = true;
    if let Some(project_dirs) = ProjectDirs::from("com", "nullptr", "wstui") {
        let config_path = project_dirs.config_dir().join("config");
        if let Ok(content) = std::fs::read_to_string(config_path) {
            for line in content.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                if let Some(eq) = line.find('=') {
                    let key = line[..eq].trim();
                    let value = line[eq + 1..].trim();
                    if key == "file_picker_command" {
                        cmd = Some(value.to_string());
                    } else if key == "auto_load_images" {
                        auto_load_images = value == "true";
                    } else if key == "auto_load_videos" {
                        auto_load_videos = value == "true";
                    } else if key == "auto_load_documents" {
                        auto_load_documents = value == "true";
                    } else if key == "auto_load_audio" {
                        auto_load_audio = value == "true";
                    } else if key == "notify_broadcasts" {
                        notify_broadcasts = value == "true";
                    }
                }
            }
        }
    }
    Config {
        file_picker_command: cmd,
        auto_load_images,
        auto_load_videos,
        auto_load_documents,
        auto_load_audio,
        notify_broadcasts,
    }
}

#[derive(Clone, Debug)]
pub struct Chat {
    pub jid: wr::JID,
    pub last_message_time: Option<i64>,
}

#[derive(Debug)]
pub enum FileMeta {
    Loaded,
    Loading,
    LoadFailed,
    Downloaded,
    Downloading,
    DownloadFailed,
}

pub enum Metadata {
    File(FileMeta),
}

pub enum AppEvent {
    DownloadFile(wr::MessageId, wr::FileId),
    DownloadFileDone(wr::MessageId, FileMeta),
    LoadFilePreview(wr::MessageId),
    SetFilePreview(wr::MessageId, Arc<str>, StatefulProtocol),
    SetFileState(wr::MessageId, FileMeta),
    EditWithExternalEditor,
}

impl fmt::Debug for AppEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppEvent::DownloadFile(message_id, file_id) => f
                .debug_tuple("DownloadFile")
                .field(message_id)
                .field(file_id)
                .finish(),
            AppEvent::DownloadFileDone(message_id, state) => f
                .debug_tuple("DownloadFileDone")
                .field(message_id)
                .field(state)
                .finish(),
            AppEvent::LoadFilePreview(message_id) => {
                f.debug_tuple("LoadFilePreview").field(message_id).finish()
            }
            AppEvent::SetFilePreview(message_id, path, _) => f
                .debug_tuple("SetFilePreview")
                .field(message_id)
                .field(path)
                .finish(),
            AppEvent::SetFileState(message_id, state) => f
                .debug_tuple("SetFileState")
                .field(message_id)
                .field(state)
                .finish(),
            AppEvent::EditWithExternalEditor => f.debug_tuple("EditWithExternalEditor").finish(),
        }
    }
}

#[derive(Debug)]
pub enum AppInput {
    Draw,
    App(AppEvent),
    Message {
        message: wr::Message,
        is_sync: bool,
    },
    WhatsApp(wr::Event),
    Terminal(Event),
}

pub enum SelectedWidget {
    ChatList,
    Input,
    MessageList,
    MessageView,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum InputReaderState {
    Running,
    Pausing,
    Paused,
    Stopped,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Key {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}
impl Key {
    pub fn c(c: char) -> Self {
        if c.is_ascii_uppercase() {
            Self {
                code: KeyCode::Char(c),
                modifiers: KeyModifiers::SHIFT,
            }
        } else {
            Self {
                code: KeyCode::Char(c),
                modifiers: KeyModifiers::NONE,
            }
        }
    }

    pub fn k(c: KeyCode) -> Self {
        Self {
            code: c,
            modifiers: KeyModifiers::NONE,
        }
    }

    pub fn ctrl(c: char) -> Self {
        Self {
            code: KeyCode::Char(c),
            modifiers: KeyModifiers::CONTROL,
        }
    }

    pub fn ctrl_shift(c: char) -> Self {
        Self {
            code: KeyCode::Char(c),
            modifiers: KeyModifiers::CONTROL | KeyModifiers::SHIFT,
        }
    }
}

pub struct App<'a> {
    pub db_handler: DatabaseHandler,
    pub media_path: PathBuf,
    pub whatsmeow_db: PathBuf,

    pub messages: HashMap<wr::MessageId, wr::Message>,
    pub chats: HashMap<wr::JID, Chat>,

    // Maps JID to display name
    pub contacts: HashMap<wr::JID, Arc<str>>,

    pub clipboard: Clipboard,

    pub chat_messages: HashMap<wr::JID, Vec<wr::MessageId>>,

    pub sorted_chats: Vec<wr::JID>,
    pub chat_list_state: ListState,

    pub history_sync_percent: Option<u8>,

    pub quoting_message: Option<wr::Message>,
    pub attached_files: Vec<(Arc<str>, wr::FileKind)>,
    pub message_list_state: MessageListState,
    pub metadata: HashMap<wr::MessageId, Metadata>,
    pub image_cache: HashMap<Arc<str>, StatefulProtocol>,
    pub default_protocol_type: ProtocolType,
    pub picker: Arc<Mutex<Picker>>,

    pub selected_widget: SelectedWidget,

    pub key_buffer: Vec<Key>,
    pub key_sequence_active: bool,

    pub show_logs: bool,
    pub show_help: bool,
    pub show_emoji_picker: bool,
    pub emoji_category_idx: usize,
    pub emoji_picker_idx: usize,
    pub emoji_search: String,
    pub emoji_search_active: bool,
    pub emoji_scroll: usize,
    pub all_emoji_categories: Vec<emoji::EmojiCategory>,

    pub vim: Vim,
    pub input_widget: TextArea<'a>,
    pub input_border: Block<'a>,

    pub contact_search_active: bool,
    pub contact_search: TextInput,
    pub filtered_chats: Vec<wr::JID>,

    pub should_quit: bool,
    pub auto_load_images: bool,
    pub auto_load_videos: bool,
    pub auto_load_documents: bool,
    pub auto_load_audio: bool,
    pub open_after_download: Option<wr::MessageId>,
    pub config: Config,

    pub tx: mpsc::Sender<AppInput>,
    pub rx: mpsc::Receiver<AppInput>,
    input_reader_control: Arc<(Mutex<InputReaderState>, Condvar)>,
}

impl Default for App<'_> {
    fn default() -> Self {
        let mut input_widget = TextArea::default();
        // input_widget.set_cursor_line_style(vim::Mode::Nor::default());
        input_widget.set_cursor_style(vim::Mode::Insert.cursor_style());
        // input_widget.set_block(vim::Mode::Normal.block());
        input_widget.set_placeholder_text("Type a message...");

        let picker = Picker::from_query_stdio().unwrap_or_else(|err| {
            // Fallback for non-interactive environments (e.g. CI, piped stdio).
            log::warn!(
                "Failed to query terminal image capabilities; falling back to halfblocks: {err}"
            );
            Picker::halfblocks()
        });
        let default_protocol_type = picker.protocol_type();

        let project_dirs = ProjectDirs::from("com", "nullptr", "wstui").unwrap();
        let data_dir = project_dirs.data_dir();
        fs::create_dir_all(data_dir).unwrap();

        let (tx, rx) = mpsc::channel::<AppInput>();
        let input_reader_control = Arc::new((Mutex::new(InputReaderState::Running), Condvar::new()));

        let config = load_config();

        Self {
            db_handler: DatabaseHandler::new(&data_dir.join("whatsapp.db")),
            media_path: data_dir.join("media"),
            whatsmeow_db: data_dir.join("whatsmeow.db"),

            clipboard: Clipboard::new().unwrap(),

            messages: HashMap::new(),
            chats: HashMap::new(),
            contacts: HashMap::new(),
            chat_messages: HashMap::new(),

            sorted_chats: Vec::new(),
            chat_list_state: ListState::default(),

            message_list_state: MessageListState::default(),
            metadata: HashMap::new(),
            history_sync_percent: None,
            image_cache: HashMap::new(),
            default_protocol_type,
            quoting_message: None,
            attached_files: Vec::new(),
            picker: Arc::new(Mutex::new(picker)),
            selected_widget: SelectedWidget::ChatList,

            key_buffer: Vec::new(),
            key_sequence_active: false,

            contact_search_active: false,
            contact_search: TextInput::new(),
            filtered_chats: Vec::new(),

            show_logs: false,
            show_help: false,
            show_emoji_picker: false,
            emoji_category_idx: 0,
            emoji_picker_idx: 0,
            emoji_search: String::new(),
            emoji_search_active: false,
            emoji_scroll: 0,
            all_emoji_categories: emoji::load_all(&project_dirs.config_dir()),
            vim: Vim::new(vim::Mode::Insert),
            input_border: vim::Mode::Insert.block(),
            input_widget,
            should_quit: false,
            auto_load_images: config.auto_load_images,
            auto_load_videos: config.auto_load_videos,
            auto_load_documents: config.auto_load_documents,
            auto_load_audio: config.auto_load_audio,
            open_after_download: None,
            config,
            tx,
            rx,
            input_reader_control,
        }
    }
}

impl App<'_> {
    pub fn run(&mut self, phone: Option<String>) {
        self.db_init();

        {
            let tx = self.tx.clone();
            wr::set_log_handler(move |msg, level| {
                let level = match level {
                    0 => log::Level::Error,
                    1 => log::Level::Warn,
                    2 => log::Level::Info,
                    3 => log::Level::Debug,
                    _ => log::Level::Trace,
                };
                log::log!(level, "{msg}");
                tx.send(AppInput::Draw).unwrap();
            });
        }
        {
            let tx = self.tx.clone();
            wr::set_event_handler(move |event| {
                tx.send(AppInput::WhatsApp(event)).unwrap();
            })
        }
        {
            let tx = self.tx.clone();
            wr::set_message_handler(move |message, is_sync| {
                tx.send(AppInput::Message { message, is_sync }).unwrap();
                tx.send(AppInput::Draw).unwrap();
            });
        }

        info!("Starting WhatsRust Client...");
        wr::new_client(self.whatsmeow_db.to_str().unwrap());
        info!("WhatsRust Client started");

        // Single dedicated thread for all CGo downloads. Calling Go from many Rust-spawned
        // threads can crash even with a mutex; one long-lived worker avoids that.
        let (download_tx, download_rx) = mpsc::channel::<(wr::MessageId, wr::FileId)>();
        let media_path = self.media_path.to_owned();
        let app_tx = self.tx.clone();
        thread::spawn(move || {
            for (message_id, file_id) in download_rx {
                let result = wr::download_file(&file_id, &media_path);
                let state = if result.is_err() {
                    FileMeta::DownloadFailed
                } else {
                    FileMeta::Downloaded
                };
                app_tx
                    .send(AppInput::App(AppEvent::SetFileState(message_id, state)))
                    .unwrap();
            }
        });

        // thread::spawn(|| {
        wr::connect(move |data| {
            qr2term::print_qr(data).unwrap();
            if let Some(phone) = phone.as_ref() {
                let code = wr::pair_phone(phone);
                println!("Pairing code: {}", code);
            }
        });
        // });

        let mut terminal = match ratatui::try_init() {
            Ok(terminal) => terminal,
            Err(e) => {
                error!("Failed to initialize terminal UI: {e}");
                eprintln!("Failed to initialize terminal UI: {e}");
                return;
            }
        };

        {
            let tx = self.tx.clone();
            let input_reader_control = Arc::clone(&self.input_reader_control);
            thread::spawn(move || {
                loop {
                    {
                        let (state_lock, state_changed) = &*input_reader_control;
                        let mut state = state_lock.lock().unwrap();
                        loop {
                            match *state {
                                InputReaderState::Running => break,
                                InputReaderState::Pausing => {
                                    *state = InputReaderState::Paused;
                                    state_changed.notify_all();
                                }
                                InputReaderState::Paused => {
                                    state = state_changed.wait(state).unwrap();
                                }
                                InputReaderState::Stopped => return,
                            }
                        }
                    }

                    match event::poll(Duration::from_millis(50)) {
                        Ok(true) => match event::read() {
                            Ok(event) => {
                                if let Err(e) = tx.send(AppInput::Terminal(event)) {
                                    error!("Failed to send terminal event: {:?}", e);
                                    break;
                                }
                            }
                            Err(e) => {
                                error!("Failed to read terminal event: {e}");
                                thread::sleep(Duration::from_millis(50));
                            }
                        },
                        Ok(false) => {}
                        Err(e) => {
                            error!("Failed to poll terminal events: {e}");
                            thread::sleep(Duration::from_millis(50));
                        }
                    }
                }
            });
        }

        terminal.draw(|frame| ui::draw(frame, self)).unwrap();

        loop {
            let msg = self.rx.recv();
            // info!("Received message: {:?}", &msg);
            let should_draw = match msg {
                Ok(AppInput::App(event)) => match event {
                    AppEvent::EditWithExternalEditor => {
                        self.suspend_input_reader();
                        stdout().execute(LeaveAlternateScreen).unwrap();
                        disable_raw_mode().unwrap();
                        let edit_result = edit::edit(self.input_widget.lines().join("\n"));
                        stdout().execute(EnterAlternateScreen).unwrap();
                        enable_raw_mode().unwrap();
                        terminal.clear().unwrap();
                        self.resume_input_reader();

                        if let Ok(text) = edit_result {
                            self.input_widget.select_all();
                            self.input_widget.delete_next_char();
                            self.input_widget.insert_str(&text);
                        } else {
                            error!("Failed to launch external editor");
                        }
                        true
                    }
                    AppEvent::SetFilePreview(message_id, file_path, img) => {
                        self.image_cache.insert(file_path.clone(), img);
                        self.metadata
                            .insert(message_id.clone(), Metadata::File(FileMeta::Loaded));

                        trace!("Set file preview for message: {:?}", message_id);

                        true
                    }
                    AppEvent::LoadFilePreview(message_id) => {
                        if !matches!(
                            self.metadata.get(&message_id),
                            Some(Metadata::File(FileMeta::Loading))
                        ) {
                            self.metadata
                                .insert(message_id.clone(), Metadata::File(FileMeta::Loading));

                            let tx = self.tx.clone();
                            let media_path = self.media_path.to_owned();
                            let picker = Arc::clone(&self.picker);

                            let file = match &self.messages.get(&message_id).unwrap().message {
                                wr::MessageContent::File(f) => Some(f.clone()),
                                _ => None,
                            };
                            if let Some(file) = file {
                                thread::spawn(move || {
                                    let binding = file.path.to_string();
                                    let path = std::path::Path::new(&binding);
                                    let image_res = image::ImageReader::open(media_path.join(path))
                                        .unwrap()
                                        .decode();

                                    if let Ok(image_src) = image_res {
                                        let mut img =
                                            picker.lock().unwrap().new_resize_protocol(image_src);
                                        img.resize_encode(
                                            &Resize::Scale(None),
                                            Rect {
                                                x: 0,
                                                y: 0,
                                                width: IMAGE_WIDTH as u16,
                                                height: IMAGE_HEIGHT as u16,
                                            },
                                        );

                                        tx.send(AppInput::App(AppEvent::SetFilePreview(
                                            message_id.clone(),
                                            file.path.clone(),
                                            img,
                                        )))
                                        .unwrap();
                                    } else {
                                        tx.send(AppInput::App(AppEvent::SetFileState(
                                            message_id.clone(),
                                            FileMeta::LoadFailed,
                                        )))
                                        .unwrap();
                                    }
                                });
                            } else {
                                error!("Expected a file message for preview");
                            }
                        }
                        false // We will redraw after the preview is loaded
                    }
                    AppEvent::SetFileState(message_id, state) => {
                        let is_downloaded = matches!(state, FileMeta::Downloaded);
                        self.metadata
                            .insert(message_id.clone(), Metadata::File(state));

                        if is_downloaded {
                            if self.open_after_download.as_ref() == Some(&message_id) {
                                self.open_after_download = None;
                                if let Some(msg) = self.messages.get(&message_id) {
                                    if let wr::MessageContent::File(content) = &msg.message {
                                        let path = self.media_path.join(content.path.as_ref());
                                        open::that(path).ok();
                                    }
                                }
                            }
                        }

                        true
                    }
                    AppEvent::DownloadFile(message_id, file_id) => {
                        if matches!(
                            self.metadata.get(&message_id),
                            Some(Metadata::File(FileMeta::Downloading))
                        ) {
                            false
                        } else {
                            self.metadata
                                .insert(message_id.clone(), Metadata::File(FileMeta::Downloading));
                            download_tx.send((message_id, file_id)).unwrap();
                            false
                        }
                    }
                    AppEvent::DownloadFileDone(message_id, state) => {
                        self.metadata
                            .insert(message_id.clone(), Metadata::File(state));
                        true
                    }
                },
                Ok(AppInput::WhatsApp(event)) => match event {
                    wr::Event::AppStateSyncComplete => {
                        self.get_contacts();
                        self.sort_chats();

                        true
                    }
                    wr::Event::SyncProgress(percent) => {
                        self.history_sync_percent = Some(percent);
                        true
                    }
                    wr::Event::Receipt {
                        kind,
                        chat,
                        message_ids,
                    } => {
                        debug!(
                            "Received receipt: {:?} for chat: {:?} with messages: {:?}",
                            kind, chat, message_ids
                        );
                        for msg_id in message_ids {
                            if let Some(message) = self.messages.get_mut(&msg_id) {
                                message.info.read_by += 1;
                                self.db_handler.add_message(message);
                            }
                        }
                        true
                    }
                },
                Ok(AppInput::Message { message: msg, is_sync }) => {
                    if !is_sync {
                        self.handle_notification(&msg);
                    }

                    self.db_handler.add_message(&msg);
                    self.add_message(msg);

                    let chat_jid = self.get_selected_chat();

                    self.sort_chats();

                    self.select_chat(chat_jid);
                    false // We will redraw manually
                }
                Ok(AppInput::Terminal(event)) => {
                    self.on_event(event);
                    true
                }
                Ok(AppInput::Draw) => true,
                Err(_) => {
                    error!("Failed to receive input from channel");
                    true
                }
            };

            if should_draw {
                terminal.draw(|frame| ui::draw(frame, self)).unwrap();
            }

            if self.should_quit {
                break;
            }
        }

        self.stop_input_reader();
        ratatui::restore();
        wr::disconnect();
    }

    fn key_matches(&mut self, expected: &[Key]) -> bool {
        if self.key_buffer.len() == expected.len()
            && self
                .key_buffer
                .iter()
                .zip(expected.iter())
                .all(|(a, b)| a == b)
        {
            self.key_buffer.clear();
            return true;
        }

        if self.key_buffer.len() < expected.len()
            && self
                .key_buffer
                .iter()
                .zip(expected.iter())
                .all(|(a, b)| a == b)
        {
            self.key_sequence_active = true;
        }
        false
    }

    fn db_init(&mut self) {
        self.db_handler.init();

        info!("Reading database");
        for chat in self.db_handler.get_chats() {
            self.chats.insert(chat.jid.clone(), chat);
        }
        for (jid, name) in self.db_handler.get_contacts() {
            self.contacts.insert(jid, name);
        }

        for message in self.db_handler.get_messages() {
            self.add_message(message);
        }
        self.sort_chats();
    }

    /// Display name for a JID (chat or sender). Falls back to the JID string if not in contacts.
    pub fn contact_name(&self, jid: &wr::JID) -> Arc<str> {
        self.contacts
            .get(jid)
            .cloned()
            .unwrap_or_else(|| jid.0.clone())
    }

    fn handle_notification(&self, message: &wr::Message) {
        if message.info.is_from_me {
            return;
        }

        if !self.config.notify_broadcasts && message.info.chat.0.contains("@broadcast") {
            return;
        }

        let chat_settings = wr::get_chat_settings(&message.info.chat);
        info!("Chat settings for {:?}: {:?}", message.info.chat, chat_settings);
        if chat_settings.found {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|duration| duration.as_secs() as i64)
                .unwrap_or_default();
            if chat_settings.muted_until > now {
                return;
            }
        }

        let summary = self.contact_name(&message.info.sender);
        let body = match &message.message {
            wr::MessageContent::Text(text) => text.to_string(),
            wr::MessageContent::File(file) => {
                let body = if let Some(caption) = &file.caption {
                    caption.to_string()
                } else {
                    match file.kind {
                        wr::FileKind::Image => "Sent an image".to_string(),
                        wr::FileKind::Video => "Sent a video".to_string(),
                        wr::FileKind::Audio => "Sent an audio message".to_string(),
                        wr::FileKind::Document => "Sent a document".to_string(),
                        wr::FileKind::Sticker => "Sent a sticker".to_string(),
                    }
                };
                if message.info.is_view_once {
                    format!("{body} (view once)")
                } else {
                    body
                }
            }
        };

        if let Err(err) = Notification::new().summary(&summary).body(&body).show() {
            error!("Failed to show desktop notification: {err}");
        }
    }

    fn suspend_input_reader(&self) {
        let (state_lock, state_changed) = &*self.input_reader_control;
        let mut state = state_lock.lock().unwrap();

        match *state {
            InputReaderState::Stopped | InputReaderState::Paused => return,
            InputReaderState::Running => {
                *state = InputReaderState::Pausing;
                state_changed.notify_all();
            }
            InputReaderState::Pausing => {}
        }

        while *state != InputReaderState::Paused && *state != InputReaderState::Stopped {
            state = state_changed.wait(state).unwrap();
        }
    }

    fn resume_input_reader(&self) {
        let (state_lock, state_changed) = &*self.input_reader_control;
        let mut state = state_lock.lock().unwrap();

        if *state != InputReaderState::Stopped {
            *state = InputReaderState::Running;
            state_changed.notify_all();
        }
    }

    fn stop_input_reader(&self) {
        let (state_lock, state_changed) = &*self.input_reader_control;
        let mut state = state_lock.lock().unwrap();
        *state = InputReaderState::Stopped;
        state_changed.notify_all();
    }

    fn on_event(&mut self, event: Event) {
        // Handle widget transitions
        if let Event::Key(key_event) = event {
            if key_event.kind == KeyEventKind::Press {
                self.key_sequence_active = false;

                let key = Key {
                    code: key_event.code,
                    modifiers: key_event.modifiers,
                };
                if key == Key::k(KeyCode::Esc) && self.key_buffer.len() > 0 {
                    self.key_buffer.clear();
                    return;
                }

                if key_event.code == KeyCode::Char('?') {
                    let in_insert = matches!(self.selected_widget, SelectedWidget::Input)
                        && self.vim.mode == vim::Mode::Insert;
                    if !in_insert || self.show_help {
                        self.show_help = !self.show_help;
                        return;
                    }
                }
                if self.show_help {
                    if key == Key::k(KeyCode::Esc) {
                        self.show_help = false;
                    }
                    return;
                }

                if self.show_emoji_picker {
                    if self.emoji_search_active {
                        match key.code {
                            KeyCode::Esc => {
                                self.emoji_search.clear();
                                self.emoji_search_active = false;
                                self.emoji_picker_idx = 0;
                                self.emoji_scroll = 0;
                            }
                            KeyCode::Enter => {
                                let results = self.filtered_emojis();
                                if self.emoji_picker_idx < results.len() {
                                    self.input_widget.insert_str(&results[self.emoji_picker_idx].char);
                                }
                            }
                            KeyCode::Up => {
                                self.emoji_picker_idx =
                                    self.emoji_picker_idx.saturating_sub(emoji::GRID_COLS);
                            }
                            KeyCode::Down => {
                                self.emoji_picker_idx =
                                    (self.emoji_picker_idx + emoji::GRID_COLS)
                                        .min(self.filtered_emojis().len().saturating_sub(1));
                            }
                            KeyCode::Char('/') => {
                                self.emoji_search.clear();
                                self.emoji_search_active = false;
                                self.emoji_picker_idx = 0;
                                self.emoji_scroll = 0;
                            }
                            KeyCode::Backspace => {
                                self.emoji_search.pop();
                                self.emoji_picker_idx = 0;
                            }
                            KeyCode::Char(c) => {
                                self.emoji_search.push(c);
                                self.emoji_picker_idx = 0;
                            }
                            _ => {}
                        }
                    } else {
                        let cat_len = self.all_emoji_categories[self.emoji_category_idx].emojis.len();
                        match key.code {
                            KeyCode::Esc => {
                                self.show_emoji_picker = false;
                            }
                            KeyCode::Left | KeyCode::Char('H') => {
                                self.emoji_category_idx = self
                                    .emoji_category_idx
                                    .saturating_sub(1);
                                self.emoji_picker_idx = 0;
                                self.emoji_scroll = 0;
                            }
                            KeyCode::Right | KeyCode::Char('L') => {
                                self.emoji_category_idx = (self.emoji_category_idx + 1)
                                    .min(self.all_emoji_categories.len().saturating_sub(1));
                                self.emoji_picker_idx = 0;
                                self.emoji_scroll = 0;
                            }
                            KeyCode::Char('h') => {
                                self.emoji_picker_idx =
                                    self.emoji_picker_idx.saturating_sub(1);
                            }
                            KeyCode::Char('l') => {
                                self.emoji_picker_idx = (self.emoji_picker_idx + 1)
                                    .min(cat_len.saturating_sub(1));
                            }
                            KeyCode::Up | KeyCode::Char('k') => {
                                self.emoji_picker_idx =
                                    self.emoji_picker_idx.saturating_sub(emoji::GRID_COLS);
                            }
                            KeyCode::Down | KeyCode::Char('j') => {
                                self.emoji_picker_idx = (self.emoji_picker_idx + emoji::GRID_COLS)
                                    .min(cat_len.saturating_sub(1));
                            }
                            KeyCode::Char('/') => {
                                self.emoji_search.clear();
                                self.emoji_search_active = true;
                                self.emoji_picker_idx = 0;
                                self.emoji_scroll = 0;
                            }
                            KeyCode::Enter => {
                                if self.emoji_picker_idx < cat_len {
                                    self.input_widget.insert_str(
                                        &self.all_emoji_categories[self.emoji_category_idx].emojis
                                            [self.emoji_picker_idx]
                                            .char,
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                    return;
                }

                self.key_buffer.push(key);

                if self.key_matches(&[Key::ctrl('q')]) {
                    self.db_handler.stop();
                    self.should_quit = true;
                    return;
                }

                if self.key_matches(&[Key::ctrl_shift('l')]) {
                    self.show_logs = !self.show_logs;
                    return;
                }

                if self.key_matches(&[Key::ctrl('p')]) {
                    let next = {
                        let mut picker = self.picker.lock().unwrap();
                        let current = picker.protocol_type();
                        let next = if current == ProtocolType::Halfblocks {
                            self.default_protocol_type
                        } else {
                            ProtocolType::Halfblocks
                        };
                        picker.set_protocol_type(next);
                        next
                    };
                    self.image_cache.clear();
                    for (message_id, meta) in self.metadata.iter_mut() {
                        if let Metadata::File(FileMeta::Loaded) = meta {
                            if let Some(msg) = self.messages.get(message_id) {
                                if let wr::MessageContent::File(file) = &msg.message {
                                    if matches!(
                                        file.kind,
                                        wr::FileKind::Image | wr::FileKind::Sticker
                                    ) {
                                        *meta = Metadata::File(FileMeta::Downloaded);
                                    }
                                }
                            }
                        }
                    }
                    debug!("Image protocol: {:?}", next);
                    return;
                }

                match self.selected_widget {
                    SelectedWidget::ChatList => {
                        if self.key_matches(&[Key::ctrl('l')]) {
                            self.selected_widget = SelectedWidget::MessageList;
                            self.input_widget.select_all();
                            return;
                        }
                    }
                    SelectedWidget::Input => {
                        if self.key_matches(&[Key::ctrl('k')]) {
                            self.selected_widget = SelectedWidget::MessageList;
                            return;
                        }
                        if self.key_matches(&[Key::ctrl('h')]) {
                            self.selected_widget = SelectedWidget::ChatList;
                            return;
                        }
                    }
                    SelectedWidget::MessageList => {
                        if self.key_matches(&[Key::ctrl('j')]) {
                            self.selected_widget = SelectedWidget::Input;
                            return;
                        }
                        if self.key_matches(&[Key::ctrl('h')]) {
                            self.selected_widget = SelectedWidget::ChatList;
                            return;
                        }
                    }
                    SelectedWidget::MessageView => {
                        if self.key_matches(&[Key::k(KeyCode::Esc)]) {
                            self.selected_widget = SelectedWidget::MessageList;
                            return;
                        }
                    }
                }
            }
        }

        match self.selected_widget {
            SelectedWidget::ChatList => {
                self.chat_list_on_event(&event);
            }
            SelectedWidget::MessageList => {
                self.message_list_on_event(&event);
            }
            SelectedWidget::Input => {
                self.input_on_event(&event);
            }
            SelectedWidget::MessageView => {}
        }

        if let Event::Key(_) = event {
            if self.key_sequence_active == false {
                self.key_buffer.clear();
            }
        }
    }

    fn input_on_event(&mut self, event: &Event) {
        if let Event::Key(key) = *event
            && key.kind == KeyEventKind::Press
        {
            if self.key_matches(&[Key::ctrl('x')]) {
                if let Some(c) = self.get_selected_chat() {
                    let text = self.input_widget.lines().join("\n");

                    if self.attached_files.is_empty() {
                        let msg = wr::MessageContent::Text(text.into());
                        wr::send_message(&c, &msg, self.quoting_message.as_ref());
                    } else {
                        for (path, typ) in self.attached_files.drain(..) {
                            let msg = wr::MessageContent::File(wr::FileContent {
                                kind: typ,
                                path,
                                file_id: "".into(),
                                caption: Some(text.clone().into()),
                            });
                            wr::send_message(&c, &msg, self.quoting_message.as_ref());
                        }
                    }

                    self.input_widget.select_all();
                    self.input_widget.delete_next_char();
                    self.quoting_message = None;
                }
                return;
            } else if self.key_matches(&[Key::ctrl('e')]) {
                self.tx.send(AppInput::App(AppEvent::EditWithExternalEditor)).unwrap();
            }
            if self.vim.mode == vim::Mode::Normal {
                if self.key_matches(&[Key::c(' '), Key::c('r')]) {
                    self.quoting_message = None;
                    return;
                }

                if self.key_matches(&[Key::c(' '), Key::c('a'), Key::c('r')]) {
                    self.attached_files.pop();
                } else if self.key_matches(&[Key::c(' '), Key::c('a'), Key::c('R')]) {
                    self.attached_files.clear();
                }
                if self.key_matches(&[Key::c(' '), Key::c('a'), Key::c('f')]) {
                    for path in self.pick_files() {
                        let kind = detect_file_kind(path.to_str().unwrap());
                        self.attached_files
                            .push((path.to_str().unwrap().into(), kind));
                    }
                } else if self.key_matches(&[Key::c(' '), Key::c('a'), Key::c('e')]) {
                    self.show_emoji_picker = !self.show_emoji_picker;
                    self.emoji_category_idx = 0;
                    self.emoji_picker_idx = 0;
                } else if self.key_matches(&[Key::c(' '), Key::c('p')]) {
                    if let Ok(text) = self.clipboard.get_text() {
                        self.input_widget.insert_str(&text);
                    } else {
                        error!("Failed to get text from clipboard");
                    }
                } else if self.key_matches(&[Key::c(' '), Key::c('l'), Key::c('i')]) {
                    self.toggle_auto_load_images();
                } else if self.key_matches(&[Key::c(' '), Key::c('l'), Key::c('v')]) {
                    self.toggle_auto_load_videos();
                } else if self.key_matches(&[Key::c(' '), Key::c('l'), Key::c('d')]) {
                    self.toggle_auto_load_documents();
                } else if self.key_matches(&[Key::c(' '), Key::c('l'), Key::c('a')]) {
                    self.toggle_auto_load_audio();
                }
            }
        }

        if !self.key_sequence_active {
            self.vim = match self
                .vim
                .transition(event.clone().into(), &mut self.input_widget)
            {
                vim::Transition::Mode(mode) if self.vim.mode != mode => {
                    self.input_border = mode.block();
                    self.input_widget.set_cursor_style(mode.cursor_style());
                    Vim::new(mode)
                }
                vim::Transition::Nop | vim::Transition::Mode(_) => self.vim.clone(),
                vim::Transition::Pending(input) => self.vim.with_pending(input),
            };
        }
    }

    fn chat_list_on_event(&mut self, event: &Event) {
        if let Event::Key(key) = event {
            if key.kind == KeyEventKind::Press {
                if self.key_matches(&[Key::k(KeyCode::Esc)]) {
                    let chat_jid = self.get_selected_chat();

                    self.contact_search_active = false;
                    self.contact_search.clean();

                    self.select_chat(chat_jid);

                    return;
                }

                if !self.contact_search_active {
                    let mut moved = false;
                    if self.key_matches(&[Key::c('j')]) {
                        self.chat_list_state.select_next();
                        moved = true;
                    } else if self.key_matches(&[Key::c('k')]) {
                        self.chat_list_state.select_previous();
                        moved = true;
                    }
                    if moved {
                        // Bound the selected index to the number of chats
                        let len = self.sorted_chats.len();
                        if len == 0 {
                            self.chat_list_state.select(None);
                            return;
                        } else if let Some(selected) = self.chat_list_state.selected() {
                            if selected >= len {
                                self.chat_list_state.select(Some(len.saturating_sub(1)));
                            }
                        }

                        self.sort_chat_messages(self.get_selected_chat().unwrap());
                        self.message_list_state.reset();
                    }

                    if self.key_matches(&[Key::k(KeyCode::Enter)]) {
                        if self.chat_list_state.selected().is_some() {
                            self.message_list_state.reset();
                            self.selected_widget = SelectedWidget::Input;
                        }
                    } else if self.key_matches(&[Key::c('/')]) {
                        self.contact_search_active = true;
                    }
                } else {
                    match key.code {
                        // KeyCode::Enter => self.contact_search_active.submit_message(),
                        KeyCode::Char(to_insert) => {
                            self.contact_search.enter_char(to_insert);
                            self.update_filtered_chats();
                        }
                        KeyCode::Backspace => {
                            self.contact_search.delete_char();
                            self.update_filtered_chats();
                        }
                        KeyCode::Left => self.contact_search.move_cursor_left(),
                        KeyCode::Right => self.contact_search.move_cursor_right(),
                        KeyCode::Enter => {
                            self.contact_search_active = false;
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    pub fn get_selected_chat(&self) -> Option<wr::JID> {
        self.chat_list_state.selected().map(|index| {
            if self.contact_search.input.is_empty() {
                self.sorted_chats[index].clone()
            } else {
                self.filtered_chats[index].clone()
            }
        })
    }

    pub fn select_chat(&mut self, jid: Option<wr::JID>) {
        let target_list = if self.contact_search.input.is_empty() {
            &self.sorted_chats
        } else {
            &self.filtered_chats
        };

        if let Some(jid) = jid
            && let Some(index) = target_list.iter().position(|chat_jid| chat_jid == &jid)
        {
            self.chat_list_state.select(Some(index));
        } else if self.sorted_chats.len() > 0 {
            self.chat_list_state.select(Some(0));
        } else {
            self.chat_list_state.select(None);
        }
    }

    fn update_filtered_chats(&mut self) {
        let query = self.contact_search.input.to_lowercase();
        self.filtered_chats = self
            .sorted_chats
            .iter()
            .filter(|chat| {
                let name = self.contact_name(&chat).to_lowercase();
                name.contains(&query)
            })
            .map(|chat| chat.clone())
            .collect();

        if self.filtered_chats.len() > 0 {
            self.chat_list_state.select(Some(0));
        } else {
            self.chat_list_state.select(None);
        }
    }

    fn message_list_on_event(&mut self, event: &Event) {
        if let Event::Key(key) = event
            && key.kind == KeyEventKind::Press
        {
            if self.key_matches(&[Key::ctrl('e')]) {
                self.message_list_state.offset = self.message_list_state.offset.saturating_sub(1);
            } else if self.key_matches(&[Key::ctrl('y')]) {
                self.message_list_state.offset = self.message_list_state.offset.saturating_add(1);
            } else if self.key_matches(&[Key::c('k')]) {
                self.message_list_state.select_next();
            } else if self.key_matches(&[Key::c('j')]) {
                self.message_list_state.select_previous();
            } else if self.key_matches(&[Key::c('G')]) {
                self.message_list_state.select_first();
            } else if self.key_matches(&[Key::c('g'), Key::c('g')]) {
                self.message_list_state.select_last();
            } else if self.key_matches(&[Key::k(KeyCode::Esc)]) {
                self.message_list_state.reset();
            } else if self.key_matches(&[Key::ctrl('n')]) {
                self.mark_current_messages_as_read();
            }

            if let Some(msg_id) = self.message_list_state.get_selected_message()
                && let Some(msg) = self.messages.get(&msg_id).cloned() {
                if self.key_matches(&[Key::c('o')]) {
                    match &msg.message {
                        wr::MessageContent::Text(text) => {
                            if let Some(url) = text
                                .match_indices("http://")
                                .chain(text.match_indices("https://"))
                                .find_map(|(start, _)| {
                                    let end = text[start..]
                                        .find(|c: char| c.is_whitespace())
                                        .map_or(text.len(), |len| start + len);
                                    Some(text[start..end].to_string())
                                })
                            {
                                open::that(url).ok();
                            }
                        }
                        wr::MessageContent::File(content) => {
                            let full_path = self.media_path.join(content.path.as_ref());
                            if full_path.exists() {
                                open::that(full_path).ok();
                            } else {
                                self.open_after_download = Some(msg.info.id.clone());
                                self.tx
                                    .send(AppInput::App(AppEvent::DownloadFile(
                                        msg.info.id.clone(),
                                        content.file_id.clone(),
                                    )))
                                    .unwrap();
                            }
                        }
                    }
                } else if self.key_matches(&[Key::c('r')]) {
                    self.quoting_message = Some(msg.clone());
                    self.selected_widget = SelectedWidget::Input;
                } else if self.key_matches(&[Key::k(KeyCode::Enter)]) {
                    self.selected_widget = SelectedWidget::MessageView;
                } else if self.key_matches(&[Key::c('y')]) {
                    match &msg.message {
                        wr::MessageContent::Text(text) => {
                            if let Err(e) = self.clipboard.set_text(text.to_string()) {
                                error!("Failed to copy text to clipboard: {:?}", e);
                            }
                        },
                        wr::MessageContent::File(content) => {
                            let path = self.media_path.join(content.path.as_ref());
                            if let Err(e) = self
                                .clipboard
                                .set_text(path.to_string_lossy().into_owned())
                            {
                                error!("Failed to copy file to clipboard: {:?}", e);
                            }
                        },
                    }
                }

                if let Some(ref quote_id) = msg.info.quote_id {
                    if self.key_matches(&[Key::c('g'), Key::c('q')]) {
                        self.message_list_state
                            .set_selected_message(quote_id.clone());
                    }
                }
            }

        }
    }

    fn mark_current_messages_as_read(&self) {
        if let Some(chat_jid) = self.get_selected_chat() {
            if let Some(selected_idx) = self.message_list_state.selected {
                if let Some(messages) = self.chat_messages.get(&chat_jid) {
                    let ids: Vec<wr::MessageId> = messages
                        .iter()
                        .rev()
                        .take(selected_idx + 1)
                        .cloned()
                        .collect();
                    wr::mark_read(&chat_jid, &ids);
                }
            }
        }
    }

    fn toggle_auto_load_images(&mut self) {
        self.auto_load_images = !self.auto_load_images;
        if !self.auto_load_images {
            self.image_cache.clear();
            for (msg_id, meta) in self.metadata.iter_mut() {
                if let Metadata::File(FileMeta::Loaded) = meta {
                    if let Some(msg) = self.messages.get(msg_id) {
                        if let wr::MessageContent::File(file) = &msg.message {
                            if matches!(file.kind, wr::FileKind::Image | wr::FileKind::Sticker) {
                                *meta = Metadata::File(FileMeta::Downloaded);
                            }
                        }
                    }
                }
            }
        }
    }

    fn toggle_auto_load_videos(&mut self) {
        self.auto_load_videos = !self.auto_load_videos;
    }

    fn toggle_auto_load_documents(&mut self) {
        self.auto_load_documents = !self.auto_load_documents;
    }

    fn toggle_auto_load_audio(&mut self) {
        self.auto_load_audio = !self.auto_load_audio;
    }

    fn pick_files(&self) -> Vec<PathBuf> {
        if let Some(template) = &self.config.file_picker_command {
            let sel_file = std::env::temp_dir().join(format!("wstui_sel_{}", std::process::id()));
            let _ = std::fs::remove_file(&sel_file);
            let cmd = template.replace("%1", sel_file.to_str().unwrap());
            let parts: Vec<&str> = cmd.split_whitespace().collect();
            if parts.is_empty() {
                return Vec::new();
            }
            let status = std::process::Command::new(parts[0])
                .args(&parts[1..])
                .status();
            match status {
                Ok(s) if s.success() => {}
                _ => return Vec::new(),
            }
            let content = std::fs::read_to_string(&sel_file).unwrap_or_default();
            let _ = std::fs::remove_file(&sel_file);
            content
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .map(PathBuf::from)
                .collect()
        } else {
            rfd::FileDialog::new()
                .pick_file()
                .into_iter()
                .collect()
        }
    }

    fn add_message(&mut self, message: wr::Message) {
        let chat_jid = message.info.chat.clone();
        self.add_or_update_chat(
            Chat {
                jid: chat_jid.clone(),
                last_message_time: Some(message.info.timestamp),
            },
            |chat| {
                if Some(message.info.timestamp) > chat.last_message_time {
                    chat.last_message_time = Some(message.info.timestamp);
                }
            },
        );

        let id = message.info.id.clone();

        // Insert the message into the messages map, if it's aleardy present,
        // updated if the message is newer.
        if let Some(existing_message) = self.messages.get_mut(&id) {
            if existing_message.info.timestamp < message.info.timestamp {
                *existing_message = message;
                self.sort_chat_messages(chat_jid.clone());
            }
        } else {
            self.messages.insert(id.clone(), message);
            self.chat_messages
                .entry(chat_jid.clone())
                .or_default()
                .push(id);
        }
    }

    fn add_or_update_chat<F: FnOnce(&mut Chat)>(&mut self, chat: Chat, callback: F) {
        if let Some(existing_chat) = self.chats.get_mut(&chat.jid) {
            callback(existing_chat);
            self.db_handler.add_chat(existing_chat);
        } else {
            self.db_handler.add_chat(&chat);
            self.chats.insert(chat.jid.clone(), chat);
        }
    }

    fn get_contacts(&mut self) {
        for (jid, name) in wr::get_contacts() {
            self.contacts.insert(jid.clone(), name.clone());
            self.db_handler.add_contact(&jid, name.as_ref());
        }
    }

    fn sort_chats(&mut self) {
        let mut entries: Vec<_> = self.chats.values().cloned().collect();
        entries.sort_by(|a, b| {
            let a_time = a.last_message_time.unwrap_or_default();
            let b_time = b.last_message_time.unwrap_or_default();
            b_time.cmp(&a_time)
        });

        self.sorted_chats = entries.iter().map(|chat| chat.jid.clone()).collect();
    }

    fn sort_chat_messages(&mut self, chat_jid: wr::JID) {
        if let Some(messages) = self.chat_messages.get_mut(&chat_jid) {
            messages.sort_by_cached_key(|msg_id| {
                self.messages
                    .get(msg_id)
                    .map(|m| m.info.timestamp)
                    .unwrap_or(i64::MIN)
            });
        }
    }

    fn filtered_emojis(&self) -> Vec<emoji::EmojiEntry> {
        let query = self.emoji_search.to_lowercase();
        self.all_emoji_categories
            .iter()
            .flat_map(|cat| cat.emojis.iter())
            .filter(|e| e.name.to_lowercase().contains(&query) || e.char.contains(&query))
            .cloned()
            .collect()
    }
}
