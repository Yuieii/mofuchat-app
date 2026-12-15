import { ConfigModel, Preferences, SpeechDictionary } from "@frontend/stores/config";
import { AppContext } from "../main";

import fs from "node:fs";
import path from "node:path";
import { BrowserWindow } from "electron";
import { platform } from "node:os";

import { IS_WINDOWS_11, MicaBrowserWindow } from "mica-electron";

// const __dirname = path.dirname(fileURLToPath(import.meta.url));

export function createBrowserWindow(context: AppContext, label: string, options?: Electron.BrowserWindowConstructorOptions) { 
    const window = new BrowserWindow({
        title: "MofuChat",
        titleBarStyle: "hidden",
        ...(platform() === "darwin" ? { transparent: true } : {}),
        ...options,
        webPreferences: {
            preload: path.resolve(__dirname, "preload.js"),
            nodeIntegration: true,
            contextIsolation: false,
            additionalArguments: [
                `--mofu-window-label=${label}`
            ]
        }
    });

    window.webContents.on("did-finish-load", () => {
        window.show();
        window.focus();
    });

    // context.prefs.applyWindowStyle(context, window);
    return window;
}

export class Prefs {
    #value: Preferences;

    constructor(value: Preferences) {
        this.#value = value;
    }

    static tryFromLocal(context: AppContext): Prefs {
        const dataPath = context.path.appDataDir();
        fs.mkdirSync(dataPath, { recursive: true });

        const configPath = path.resolve(dataPath, "config.json");
        const dictPath = path.resolve(dataPath, "speech.dict");

        const configJson = fs.readFileSync(configPath).toString();
        const config = JSON.parse(configJson) as ConfigModel;

        const dict = (() => { 
            if (fs.existsSync(dictPath)) {
                const json = fs.readFileSync(dictPath).toString();
                return JSON.parse(json) as SpeechDictionary;
            }

            const fresh = JSON.parse(configJson) as ConfigModel;
            return {
                dictionary: fresh.config.speech.dictionary,
            };
        })();

        let prefs: Preferences = {
            config,
            speechDict: dict
        };

        return new Prefs(prefs);
    }

    static tryFromOneComme(context: AppContext): Prefs {
        const dataPath = path.resolve(context.path.dataDir(), "onecomme");

        const configPath = path.resolve(dataPath, "config.json");
        const dictPath = path.resolve(dataPath, "speech.dict");

        console.log("OneComme config.json path:", configPath);

        const configJson = fs.readFileSync(configPath).toString();
        const config = JSON.parse(configJson) as ConfigModel;

        const dict = (() => {
            if (fs.existsSync(dictPath)) {
                const json = fs.readFileSync(dictPath).toString();
                return JSON.parse(json) as SpeechDictionary;
            }

            const fresh = JSON.parse(configJson) as ConfigModel;
            return {
                dictionary: fresh.config.speech.dictionary,
            };
        })();

        let prefs: Preferences = {
            config,
            speechDict: dict
        };

        return new Prefs(prefs);
    }

    static default() {
        const defaultDictionary: [from: string, to: string][] = [
            [
                "/https?:\\/\\/[-_.!~*\\'()a-zA-Z0-9;\\/?:\\@&=+\\$,%#\\u3000-\\u30FE\\u4E00-\\u9FA0\\uFF01-\\uFFE3]+/g",
                "URL"
            ],
            [
                "onecomme",
                "one-ko-mei"
            ],
            [
                "/wwwwww+/g",
                ""
            ],
            [
                "/ｗｗｗｗｗｗ+/g",
                ""
            ],
            [
                "/www+/g",
                ""
            ],
            [
                "/ｗｗｗ+/g",
                ""
            ],
            [
                "/w+$/",
                ""
            ],
            [
                "/ｗ+$/",
                ""
            ],
            [
                "/\\(ry$/",
                ""
            ],
            [
                "/（ry$/",
                ""
            ],
            [
                "/^gg$/",
                "G G"
            ],
            [
                "おｋ",
                "OK"
            ],
            [
                "おk",
                "OK"
            ],
            [
                "＾",
                ""
            ],
            [
                "^",
                ""
            ],
            [
                "§",
                ""
            ],
            [
                "´",
                ""
            ],
            [
                "¶",
                ""
            ],
            [
                "Ω",
                ""
            ],
            [
                "ω",
                ""
            ],
            [
                "Ж",
                ""
            ],
            [
                "З",
                ""
            ],
            [
                "Ф",
                ""
            ],
            [
                "д",
                ""
            ],
            [
                "/",
                ""
            ],
            [
                "‘",
                ""
            ],
            [
                "”",
                ""
            ],
            [
                "†",
                ""
            ],
            [
                "∀",
                ""
            ],
            [
                "∈",
                ""
            ],
            [
                "∋",
                ""
            ],
            [
                "∑",
                ""
            ],
            [
                "∞",
                ""
            ],
            [
                "∬",
                ""
            ],
            [
                "∮",
                ""
            ],
            [
                "∵",
                ""
            ],
            [
                "≡",
                ""
            ],
            [
                "⊂",
                ""
            ],
            [
                "⊃",
                ""
            ],
            [
                "⌒",
                ""
            ],
            [
                "■",
                ""
            ],
            [
                "□",
                ""
            ],
            [
                "▲",
                ""
            ],
            [
                "△",
                ""
            ],
            [
                "▼",
                ""
            ],
            [
                "▽",
                ""
            ],
            [
                "◆",
                ""
            ],
            [
                "◇",
                ""
            ],
            [
                "○",
                ""
            ],
            [
                "◎",
                ""
            ],
            [
                "●",
                ""
            ],
            [
                "★",
                ""
            ],
            [
                "☆",
                ""
            ],
            [
                "☠",
                ""
            ],
            [
                "♀",
                ""
            ],
            [
                "♂",
                ""
            ],
            [
                "♡",
                ""
            ],
            [
                "♥",
                ""
            ],
            [
                "♪",
                ""
            ],
            [
                "♭",
                ""
            ],
            [
                "♯",
                ""
            ],
            [
                "〃",
                ""
            ],
            [
                "〇",
                ""
            ],
            [
                "〓",
                ""
            ],
            [
                "ヽ",
                ""
            ],
            [
                "ヾ",
                ""
            ],
            [
                "㈲",
                ""
            ],
            [
                "彡",
                ""
            ],
            [
                "＃",
                ""
            ],
            [
                "＄",
                ""
            ],
            [
                "＊",
                ""
            ],
            [
                "＼",
                ""
            ],
            [
                "＿",
                ""
            ],
            [
                "￣",
                ""
            ]
        ];

        return new Prefs({
            config: {
                config: {
                    speech: {
                        voice: "",
                        volume: 1,
                        rate: 1,
                        pitch: 1,
                        dictionary: defaultDictionary,
                    },
                    app: {
                        lang: "zh_TW"
                    },
                    ui: {
                        darkMode: false,
                    },
                    mofu: {
                        windowStyle: "normal",
                        accentProfile: {
                            hue: 340,
                            saturation: 40
                        }
                    },
                },
                __internal__: {
                    migrations: {
                        version: "0"
                    }
                },
                services: [],
            },
            speechDict: {
                dictionary: defaultDictionary
            }
        });
    }

    static invalidateFrontend(context: AppContext, label?: string) { 
        for (const win of context.windows) {
            win.webContents.send("mofu://settings/invalidated", label ?? "mofu://internal-backend");
        }
    }

    get() {
        return this.#value;
    }

    #handleMofuSettings(context: AppContext) {
        for (const win of context.windows) {
            this.applyWindowStyle(context, win);
        }
    }

    applyWindowStyle(context: AppContext, window: BrowserWindow) {
        const { windowStyle } = this.#value.config.config.ui;
        const currentPlatform = platform();
        if (currentPlatform === "darwin") {
            const vibrancy = windowStyle === "vibrancy";
            window.setVibrancy(vibrancy ? "hud" : null);
        } else if (currentPlatform === "win32") { 
            const mica = windowStyle === "mica";
            const acrylic = windowStyle === "acrylic";

            if (window instanceof MicaBrowserWindow) {
                if (mica || acrylic) {
                    const darkMode = context.preferences.config.config.ui.darkMode;
                    if (darkMode) {
                        window.setDarkTheme();
                    } else {
                        window.setLightTheme();
                    }

                    if (IS_WINDOWS_11) {
                        if (mica) {
                            window.setMicaEffect();
                        } else if (acrylic) {
                            window.setMicaAcrylicEffect();
                        }
                    } else {
                        if (acrylic) {
                            window.setAcrylic();
                        }
                    }
                } else {
                    if (IS_WINDOWS_11) {
                        window.disableDWM();
                    } else {
                        window.disableUser32();
                    }
                }
            }
        }
    }

    set(context: AppContext, preferences: Preferences) {
        this.#value = preferences;

        this.#handleMofuSettings(
            context,
            // this.#value.config.config.mofu,
            // preferences.config.config.mofu
        );

        this.save(context);
    }

    save(context: AppContext) {
        const dataPath = context.path.appDataDir();
        fs.mkdirSync(dataPath, { recursive: true });

        const configPath = path.resolve(dataPath, "config.json");
        const dictPath = path.resolve(dataPath, "speech.dict");

        const configJson = JSON.stringify(this.#value.config, null, 2);
        fs.writeFileSync(configPath, configJson);

        const dictJson = JSON.stringify(this.#value.speechDict, null, 2);
        fs.writeFileSync(dictPath, dictJson);
    }
}