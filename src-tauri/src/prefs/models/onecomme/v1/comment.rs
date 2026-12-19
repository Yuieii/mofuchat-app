use std::mem;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

/*

            "nameLengthLimit": false,
            "nameLength": 16,
            "nameCutAfterAtSign": false,
            "useNicknamesForOutput": false,
            "replaceIcons": false,
            "showIconInApp": true,
            "excludeUser": "",
            "assignNicknameFromAtSign": false,
            "nicknameSign": ">",
            "includeAnonymity": false,
            "exportFreeGift": false,
            "wordReplace": [
                [
                    "",
                    ""
                ]
            ],
            "exportExcludeUser": "",
            "excludeImage": "",
            "assignNicknameFromSign": false,
            "nicknameAccepts": [],
            "persistNickname": false,
            "systemComment": {
                "overwriteUsername": false,
                "username": "$1"
            },
            "autoTranslate": false,
            "autoTranslateSpeechType": "translated"

*/

#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct CommentConfig {
    pub exclude_user: String,
}

impl CommentConfig {
    pub fn replace(&mut self, other: Self, _app: &AppHandle) {
        let _ = mem::replace(self, other);
    }
}