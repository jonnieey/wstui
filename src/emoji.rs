use std::path::Path;

#[derive(Clone, Debug)]
pub struct EmojiEntry {
    pub char: String,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct EmojiCategory {
    pub name: String,
    pub emojis: Vec<EmojiEntry>,
}

pub const GRID_COLS: usize = 8;

fn builtin() -> Vec<EmojiCategory> {
    vec![
        EmojiCategory {
            name: "Smileys & Emotion".into(),
            emojis: vec![
                EmojiEntry { char: "😀".into(), name: "grinning".into() },
                EmojiEntry { char: "😃".into(), name: "smiley".into() },
                EmojiEntry { char: "😄".into(), name: "smile".into() },
                EmojiEntry { char: "😁".into(), name: "grin".into() },
                EmojiEntry { char: "😆".into(), name: "laughing".into() },
                EmojiEntry { char: "😅".into(), name: "sweat_smile".into() },
                EmojiEntry { char: "😂".into(), name: "joy".into() },
                EmojiEntry { char: "🤣".into(), name: "rofl".into() },
                EmojiEntry { char: "😊".into(), name: "blush".into() },
                EmojiEntry { char: "😇".into(), name: "innocent".into() },
                EmojiEntry { char: "🙂".into(), name: "slightly_smiling".into() },
                EmojiEntry { char: "😉".into(), name: "wink".into() },
                EmojiEntry { char: "😌".into(), name: "relieved".into() },
                EmojiEntry { char: "😍".into(), name: "heart_eyes".into() },
                EmojiEntry { char: "🥰".into(), name: "smiling_hearts".into() },
                EmojiEntry { char: "😘".into(), name: "kissing_heart".into() },
                EmojiEntry { char: "😗".into(), name: "kissing".into() },
                EmojiEntry { char: "😎".into(), name: "sunglasses".into() },
                EmojiEntry { char: "🤩".into(), name: "star_struck".into() },
                EmojiEntry { char: "😢".into(), name: "cry".into() },
                EmojiEntry { char: "😭".into(), name: "sob".into() },
                EmojiEntry { char: "😤".into(), name: "triumph".into() },
                EmojiEntry { char: "😠".into(), name: "angry".into() },
                EmojiEntry { char: "🤬".into(), name: "cursing".into() },
                EmojiEntry { char: "😈".into(), name: "smiling_imp".into() },
                EmojiEntry { char: "👻".into(), name: "ghost".into() },
                EmojiEntry { char: "💀".into(), name: "skull".into() },
                EmojiEntry { char: "🤡".into(), name: "clown".into() },
                EmojiEntry { char: "💩".into(), name: "poop".into() },
                EmojiEntry { char: "👽".into(), name: "alien".into() },
                EmojiEntry { char: "🤖".into(), name: "robot".into() },
            ],
        },
        EmojiCategory {
            name: "People & Body".into(),
            emojis: vec![
                EmojiEntry { char: "👍".into(), name: "thumbsup".into() },
                EmojiEntry { char: "👎".into(), name: "thumbsdown".into() },
                EmojiEntry { char: "👏".into(), name: "clap".into() },
                EmojiEntry { char: "🙌".into(), name: "raised_hands".into() },
                EmojiEntry { char: "🤝".into(), name: "handshake".into() },
                EmojiEntry { char: "✌️".into(), name: "victory".into() },
                EmojiEntry { char: "🤞".into(), name: "crossed_fingers".into() },
                EmojiEntry { char: "🫶".into(), name: "heart_hands".into() },
                EmojiEntry { char: "👋".into(), name: "wave".into() },
                EmojiEntry { char: "✋".into(), name: "raised_hand".into() },
                EmojiEntry { char: "🖐️".into(), name: "splayed_hand".into() },
                EmojiEntry { char: "🤙".into(), name: "call_me".into() },
                EmojiEntry { char: "👌".into(), name: "ok_hand".into() },
                EmojiEntry { char: "🙋".into(), name: "raising_hand".into() },
                EmojiEntry { char: "🤦".into(), name: "facepalm".into() },
                EmojiEntry { char: "🤷".into(), name: "shrug".into() },
                EmojiEntry { char: "💃".into(), name: "dancer".into() },
                EmojiEntry { char: "🕺".into(), name: "man_dancing".into() },
                EmojiEntry { char: "🧑‍💻".into(), name: "tech".into() },
                EmojiEntry { char: "👨‍💻".into(), name: "man_tech".into() },
                EmojiEntry { char: "👩‍💻".into(), name: "woman_tech".into() },
                EmojiEntry { char: "💪".into(), name: "muscle".into() },
                EmojiEntry { char: "🫡".into(), name: "salute".into() },
                EmojiEntry { char: "👀".into(), name: "eyes".into() },
                EmojiEntry { char: "👁️".into(), name: "eye".into() },
                EmojiEntry { char: "🧠".into(), name: "brain".into() },
                EmojiEntry { char: "👂".into(), name: "ear".into() },
                EmojiEntry { char: "👃".into(), name: "nose".into() },
                EmojiEntry { char: "👅".into(), name: "tongue".into() },
                EmojiEntry { char: "💋".into(), name: "kiss_mark".into() },
            ],
        },
        EmojiCategory {
            name: "Component".into(),
            emojis: vec![
                EmojiEntry { char: "⬆️".into(), name: "up".into() },
                EmojiEntry { char: "⬇️".into(), name: "down".into() },
                EmojiEntry { char: "⬅️".into(), name: "left".into() },
                EmojiEntry { char: "➡️".into(), name: "right".into() },
                EmojiEntry { char: "↗️".into(), name: "up_right".into() },
                EmojiEntry { char: "↘️".into(), name: "down_right".into() },
                EmojiEntry { char: "↙️".into(), name: "down_left".into() },
                EmojiEntry { char: "↖️".into(), name: "up_left".into() },
                EmojiEntry { char: "🔄".into(), name: "refresh".into() },
                EmojiEntry { char: "🔃".into(), name: "clockwise".into() },
                EmojiEntry { char: "➕".into(), name: "plus".into() },
                EmojiEntry { char: "➖".into(), name: "minus".into() },
                EmojiEntry { char: "✖️".into(), name: "multiply".into() },
                EmojiEntry { char: "➗".into(), name: "divide".into() },
                EmojiEntry { char: "♻️".into(), name: "recycle".into() },
                EmojiEntry { char: "⚡".into(), name: "lightning".into() },
                EmojiEntry { char: "☁️".into(), name: "cloud".into() },
                EmojiEntry { char: "⏰".into(), name: "alarm".into() },
                EmojiEntry { char: "📅".into(), name: "calendar".into() },
                EmojiEntry { char: "📛".into(), name: "name_badge".into() },
            ],
        },
        EmojiCategory {
            name: "Animals & Nature".into(),
            emojis: vec![
                EmojiEntry { char: "🐶".into(), name: "dog".into() },
                EmojiEntry { char: "🐱".into(), name: "cat".into() },
                EmojiEntry { char: "🐼".into(), name: "panda".into() },
                EmojiEntry { char: "🐨".into(), name: "koala".into() },
                EmojiEntry { char: "🐮".into(), name: "cow".into() },
                EmojiEntry { char: "🐷".into(), name: "pig".into() },
                EmojiEntry { char: "🐸".into(), name: "frog".into() },
                EmojiEntry { char: "🐵".into(), name: "monkey".into() },
                EmojiEntry { char: "🦊".into(), name: "fox".into() },
                EmojiEntry { char: "🐰".into(), name: "rabbit".into() },
                EmojiEntry { char: "🐻".into(), name: "bear".into() },
                EmojiEntry { char: "🐲".into(), name: "dragon".into() },
                EmojiEntry { char: "🦄".into(), name: "unicorn".into() },
                EmojiEntry { char: "🦋".into(), name: "butterfly".into() },
                EmojiEntry { char: "🐝".into(), name: "bee".into() },
                EmojiEntry { char: "🐞".into(), name: "ladybug".into() },
                EmojiEntry { char: "🌻".into(), name: "sunflower".into() },
                EmojiEntry { char: "🌵".into(), name: "cactus".into() },
                EmojiEntry { char: "🍀".into(), name: "clover".into() },
                EmojiEntry { char: "🌴".into(), name: "palm_tree".into() },
                EmojiEntry { char: "🌸".into(), name: "cherry_blossom".into() },
                EmojiEntry { char: "🌺".into(), name: "hibiscus".into() },
            ],
        },
        EmojiCategory {
            name: "Food & Drink".into(),
            emojis: vec![
                EmojiEntry { char: "🍕".into(), name: "pizza".into() },
                EmojiEntry { char: "🍔".into(), name: "burger".into() },
                EmojiEntry { char: "🍟".into(), name: "fries".into() },
                EmojiEntry { char: "🌭".into(), name: "hotdog".into() },
                EmojiEntry { char: "🍿".into(), name: "popcorn".into() },
                EmojiEntry { char: "🧁".into(), name: "cupcake".into() },
                EmojiEntry { char: "🍰".into(), name: "cake".into() },
                EmojiEntry { char: "🍩".into(), name: "doughnut".into() },
                EmojiEntry { char: "🍪".into(), name: "cookie".into() },
                EmojiEntry { char: "🍫".into(), name: "chocolate".into() },
                EmojiEntry { char: "🍺".into(), name: "beer".into() },
                EmojiEntry { char: "🍻".into(), name: "cheers".into() },
                EmojiEntry { char: "🥂".into(), name: "clink".into() },
                EmojiEntry { char: "🍷".into(), name: "wine".into() },
                EmojiEntry { char: "☕".into(), name: "coffee".into() },
                EmojiEntry { char: "🧋".into(), name: "bubble_tea".into() },
                EmojiEntry { char: "🥤".into(), name: "cup".into() },
                EmojiEntry { char: "🍦".into(), name: "icecream".into() },
                EmojiEntry { char: "🍉".into(), name: "watermelon".into() },
                EmojiEntry { char: "🍆".into(), name: "eggplant".into() },
                EmojiEntry { char: "🥑".into(), name: "avocado".into() },
            ],
        },
        EmojiCategory {
            name: "Travel & Places".into(),
            emojis: vec![
                EmojiEntry { char: "✈️".into(), name: "airplane".into() },
                EmojiEntry { char: "🚀".into(), name: "rocket".into() },
                EmojiEntry { char: "🚗".into(), name: "car".into() },
                EmojiEntry { char: "🚌".into(), name: "bus".into() },
                EmojiEntry { char: "🚲".into(), name: "bike".into() },
                EmojiEntry { char: "🚂".into(), name: "train".into() },
                EmojiEntry { char: "🚢".into(), name: "ship".into() },
                EmojiEntry { char: "🚁".into(), name: "helicopter".into() },
                EmojiEntry { char: "🏠".into(), name: "house".into() },
                EmojiEntry { char: "🏢".into(), name: "office".into() },
                EmojiEntry { char: "🏥".into(), name: "hospital".into() },
                EmojiEntry { char: "🏪".into(), name: "convenience_store".into() },
                EmojiEntry { char: "⛪".into(), name: "church".into() },
                EmojiEntry { char: "🌍".into(), name: "earth".into() },
                EmojiEntry { char: "🌙".into(), name: "moon".into() },
                EmojiEntry { char: "☀️".into(), name: "sun".into() },
                EmojiEntry { char: "🌈".into(), name: "rainbow".into() },
                EmojiEntry { char: "⭐".into(), name: "star".into() },
                EmojiEntry { char: "🌟".into(), name: "glowing_star".into() },
                EmojiEntry { char: "🏖️".into(), name: "beach".into() },
            ],
        },
        EmojiCategory {
            name: "Activities".into(),
            emojis: vec![
                EmojiEntry { char: "⚽".into(), name: "soccer".into() },
                EmojiEntry { char: "🏀".into(), name: "basketball".into() },
                EmojiEntry { char: "🏈".into(), name: "football".into() },
                EmojiEntry { char: "⚾".into(), name: "baseball".into() },
                EmojiEntry { char: "🎾".into(), name: "tennis".into() },
                EmojiEntry { char: "🎮".into(), name: "video_game".into() },
                EmojiEntry { char: "🎯".into(), name: "dart".into() },
                EmojiEntry { char: "🎲".into(), name: "dice".into() },
                EmojiEntry { char: "🎳".into(), name: "bowling".into() },
                EmojiEntry { char: "🏆".into(), name: "trophy".into() },
                EmojiEntry { char: "🥇".into(), name: "gold".into() },
                EmojiEntry { char: "🥈".into(), name: "silver".into() },
                EmojiEntry { char: "🥉".into(), name: "bronze".into() },
                EmojiEntry { char: "🎉".into(), name: "party".into() },
                EmojiEntry { char: "🎊".into(), name: "confetti".into() },
                EmojiEntry { char: "🎈".into(), name: "balloon".into() },
                EmojiEntry { char: "🎁".into(), name: "gift".into() },
                EmojiEntry { char: "🎵".into(), name: "music".into() },
                EmojiEntry { char: "🎶".into(), name: "notes".into() },
                EmojiEntry { char: "🎤".into(), name: "microphone".into() },
            ],
        },
        EmojiCategory {
            name: "Objects".into(),
            emojis: vec![
                EmojiEntry { char: "💡".into(), name: "bulb".into() },
                EmojiEntry { char: "🔑".into(), name: "key".into() },
                EmojiEntry { char: "🔓".into(), name: "unlock".into() },
                EmojiEntry { char: "🔐".into(), name: "locked".into() },
                EmojiEntry { char: "📱".into(), name: "phone".into() },
                EmojiEntry { char: "💻".into(), name: "laptop".into() },
                EmojiEntry { char: "⌨️".into(), name: "keyboard".into() },
                EmojiEntry { char: "🖥️".into(), name: "desktop".into() },
                EmojiEntry { char: "📷".into(), name: "camera".into() },
                EmojiEntry { char: "📝".into(), name: "memo".into() },
                EmojiEntry { char: "✏️".into(), name: "pencil".into() },
                EmojiEntry { char: "📌".into(), name: "pin".into() },
                EmojiEntry { char: "🔗".into(), name: "link".into() },
                EmojiEntry { char: "💻".into(), name: "computer".into() },
                EmojiEntry { char: "🔬".into(), name: "microscope".into() },
                EmojiEntry { char: "🔭".into(), name: "telescope".into() },
                EmojiEntry { char: "💎".into(), name: "diamond".into() },
                EmojiEntry { char: "📚".into(), name: "books".into() },
                EmojiEntry { char: "⏳".into(), name: "hourglass".into() },
                EmojiEntry { char: "🕯️".into(), name: "candle".into() },
            ],
        },
        EmojiCategory {
            name: "Symbols".into(),
            emojis: vec![
                EmojiEntry { char: "❤️".into(), name: "heart".into() },
                EmojiEntry { char: "🧡".into(), name: "orange_heart".into() },
                EmojiEntry { char: "💛".into(), name: "yellow_heart".into() },
                EmojiEntry { char: "💚".into(), name: "green_heart".into() },
                EmojiEntry { char: "💙".into(), name: "blue_heart".into() },
                EmojiEntry { char: "💜".into(), name: "purple_heart".into() },
                EmojiEntry { char: "🖤".into(), name: "black_heart".into() },
                EmojiEntry { char: "🤍".into(), name: "white_heart".into() },
                EmojiEntry { char: "💔".into(), name: "broken_heart".into() },
                EmojiEntry { char: "💕".into(), name: "two_hearts".into() },
                EmojiEntry { char: "💞".into(), name: "revolving_hearts".into() },
                EmojiEntry { char: "💗".into(), name: "heartbeat".into() },
                EmojiEntry { char: "💖".into(), name: "sparkling_heart".into() },
                EmojiEntry { char: "✨".into(), name: "sparkles".into() },
                EmojiEntry { char: "🔥".into(), name: "fire".into() },
                EmojiEntry { char: "💯".into(), name: "hundred".into() },
                EmojiEntry { char: "✅".into(), name: "check".into() },
                EmojiEntry { char: "❌".into(), name: "cross".into() },
                EmojiEntry { char: "❓".into(), name: "question".into() },
                EmojiEntry { char: "❗".into(), name: "exclamation".into() },
            ],
        },
        EmojiCategory {
            name: "Flags".into(),
            emojis: vec![
                EmojiEntry { char: "🏁".into(), name: "checkered_flag".into() },
                EmojiEntry { char: "🚩".into(), name: "triangular_flag".into() },
                EmojiEntry { char: "🎌".into(), name: "crossed_flags".into() },
                EmojiEntry { char: "🏴".into(), name: "black_flag".into() },
                EmojiEntry { char: "🏳️".into(), name: "white_flag".into() },
                EmojiEntry { char: "🏴‍☠️".into(), name: "pirate_flag".into() },
                EmojiEntry { char: "🇺🇸".into(), name: "united_states".into() },
                EmojiEntry { char: "🇬🇧".into(), name: "united_kingdom".into() },
                EmojiEntry { char: "🇫🇷".into(), name: "france".into() },
                EmojiEntry { char: "🇩🇪".into(), name: "germany".into() },
                EmojiEntry { char: "🇮🇹".into(), name: "italy".into() },
                EmojiEntry { char: "🇪🇸".into(), name: "spain".into() },
                EmojiEntry { char: "🇯🇵".into(), name: "japan".into() },
                EmojiEntry { char: "🇨🇳".into(), name: "china".into() },
                EmojiEntry { char: "🇮🇳".into(), name: "india".into() },
                EmojiEntry { char: "🇧🇷".into(), name: "brazil".into() },
                EmojiEntry { char: "🇦🇺".into(), name: "australia".into() },
                EmojiEntry { char: "🇨🇦".into(), name: "canada".into() },
                EmojiEntry { char: "🇰🇷".into(), name: "korea".into() },
                EmojiEntry { char: "🇷🇺".into(), name: "russia".into() },
            ],
        },
    ]
}

pub fn load_custom(path: &Path) -> Vec<EmojiCategory> {
    let content = match std::fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return Vec::new(),
    };

    let mut categories: Vec<EmojiCategory> = Vec::new();
    let mut current_cat: Option<usize> = None;

    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        if line.starts_with('[') {
            if let Some(end) = line.find(']') {
                let name = line[1..end].trim().to_string();
                if let Some(existing) = categories.iter().position(|c| c.name == name) {
                    current_cat = Some(existing);
                } else {
                    categories.push(EmojiCategory { name, emojis: Vec::new() });
                    current_cat = Some(categories.len() - 1);
                }
            }
            continue;
        }

        if let Some(colon) = line.find(':') {
            let ch = line[..colon].trim();
            let name = line[colon + 1..].trim();
            if !ch.is_empty() && !name.is_empty() {
                let entry = EmojiEntry { char: ch.to_string(), name: name.to_string() };
                match current_cat {
                    Some(idx) => categories[idx].emojis.push(entry),
                    None => {
                        // No category started yet, create "Custom"
                        categories.push(EmojiCategory { name: "Custom".into(), emojis: vec![entry] });
                        current_cat = Some(categories.len() - 1);
                    }
                }
            }
        }
    }

    categories
}

pub fn merge(builtin: Vec<EmojiCategory>, custom: Vec<EmojiCategory>) -> Vec<EmojiCategory> {
    let mut all = builtin;
    for cat in custom {
        if let Some(existing) = all.iter_mut().find(|c| c.name == cat.name) {
            for entry in cat.emojis {
                if !existing.emojis.iter().any(|e| e.name == entry.name) {
                    existing.emojis.push(entry);
                }
            }
        } else {
            all.push(cat);
        }
    }
    all
}

pub fn load_all(config_dir: &Path) -> Vec<EmojiCategory> {
    let built = builtin();
    let custom_path = config_dir.join("emojis.conf");
    let custom = load_custom(&custom_path);
    merge(built, custom)
}
