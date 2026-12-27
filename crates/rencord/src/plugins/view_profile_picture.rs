// DivineCord - Created by DivineLegendary. Based on RustCord by VRonGitHub (PolyForm Noncommercial 1.0.0).
//! ViewProfilePicture, after the BetterDiscord plugin by Skamt: buttons in a
//! profile's banner that open the avatar and the banner at full size.
//! DivineCord draws them.

use crate::{Category, Plugin, PluginMeta};

pub const ID: &str = "ViewProfilePicture";

pub struct ViewProfilePicture;

impl Plugin for ViewProfilePicture {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: ID,
            name: "ViewProfilePicture",
            description: "Adds buttons to profiles that open the avatar and the banner at full size.",
            authors: &["DivineCord", "EpicSkydex"],
            vencord_equivalent: None,
            default_enabled: false,
            category: Category::FriendsAndProfiles,
        }
    }
}
