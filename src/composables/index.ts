import { computed, customRef, ref, toRef, watch } from "vue";
import { ConfigStore, MofuWindowStyles } from "@/stores/config";

function getDarkMode() {
    // console.log("Query: dark mode:", ConfigStore.data );
    return ConfigStore.config(c => c.config.ui.darkMode) ?? false;
}

export function useTheme() {
    const isDark = toRef(() => { 
        return getDarkMode();
    });

    const isLight = toRef(() => { 
        return !getDarkMode();
    });

    const isAccentTheme = toRef(() => {
        return (ConfigStore.config(c => c.config.ui.theme) ?? "accent") === "accent";
    });

    const theme = toRef(() => {
        const theme = ConfigStore.config(c => c.config.ui.theme) ?? "accent";
        if (theme === "accent") {
            return getDarkMode() ? "dark" : "light";
        }
        
        return theme;
    });

    return { isDark, isLight, theme, isAccentTheme };
}

export function useDebouncedComputed<T>(value: { get(): T, set(value: T): void }, delay: number = 1000) {
    let timeout: number | undefined;
    let temp: T | null = null;
    
    return customRef((track, trigger) => ({
        get() {
            track();
            if (typeof timeout !== "undefined") {
                return temp!;
            }

            return value.get();
        },
        set(newValue: T) {
            temp = newValue;
            trigger();

            window.clearTimeout(timeout);
            timeout = window.setTimeout(() => {
                value.set(newValue);
                timeout = undefined;
                trigger();
            }, delay);
        }
    }));
}

export function useDebouncedRefNoTemp<T>(value: T, delay: number = 1000) {
    let timeout: number | undefined;

    return customRef((track, trigger) => ({
        get() {
            track();
            return value;
        },
        set(newValue: T) {
            window.clearTimeout(timeout);
            timeout = window.setTimeout(() => {
                value = newValue;
                trigger();
            }, delay);
        }
    }));
}

export function useDebouncedRef<T>(value: T, delay: number = 1000) {
    let timeout: number | undefined;
    let temp: T | null = null;

    return customRef((track, trigger) => ({
        get() {
            track();
            if (typeof timeout !== "undefined") {
                return temp!;
            }

            return value;
        },
        set(newValue: T) {
            temp = newValue;
            trigger();

            window.clearTimeout(timeout);
            timeout = window.setTimeout(() => {
                value = newValue;
                timeout = undefined;
                trigger();
            }, delay);
        }
    }));
}

export function useWindowStyling() {
    const { theme, isLight } = useTheme();
    
    // const currentStyling = toRef(() => {
    //     // console.log("Query: mofu:", ConfigStore.data );
    //     return ConfigStore.data?.config.mofu.windowStyle ?? "normal";
    // });

    const currentStyling = ref<MofuWindowStyles>("normal");

    watch(() => ConfigStore, value => {
        const data = value.data;
        if (!data) return;

        currentStyling.value = ConfigStore.config(c => c.config.ui.windowStyle)!;
    }, {
        deep: true,
        immediate: true,
    });
    
    const isNormalStyling = toRef(() => {
        const style = currentStyling.value;
        return style == "normal";
    });

    const isMica = toRef(() => currentStyling.value == "mica");

    const isAcrylic = toRef(() => currentStyling.value == "acrylic");

    const lightBackground = toRef(() => {
        const table: Partial<Record<MofuWindowStyles, string>> = {
            normal:   "bg-[#fffe]",
            mica:     "",
            acrylic:  "bg-[#fff8]",
            vibrancy: "bg-[#fff5]",
            glass:    "bg-[#fff5]"
        };

        return [table[currentStyling.value] ?? table.normal, "scheme-only-light"];
    });

    const darkBackground = toRef(() => {
        const table: Partial<Record<MofuWindowStyles, string>> = {
            normal:   "bg-accent-900 bg-accent-alpha-95",
            mica:     "bg-accent-800 bg-accent-alpha-20",
            acrylic:  "bg-accent-800 bg-accent-alpha-70",
            vibrancy: "bg-accent-800 bg-accent-alpha-20",
            glass:    "bg-accent-800 bg-accent-alpha-20"
        };

        return [table[currentStyling.value] ?? table.normal, "scheme-only-dark"];
    });

    const leonidaBackground = toRef(() => {
        const table: Partial<Record<MofuWindowStyles, string>> = {
            normal:   "bg-linear-leonida bg-linear-leonida-alpha-35 " + (isLight.value ? "bg-[#fffe]" : "bg-accent-900 bg-accent-alpha-90"),
            mica:     "bg-linear-leonida bg-linear-leonida-alpha-20 ",
            acrylic:  "bg-linear-leonida bg-linear-leonida-alpha-20 " + (isLight.value ? "bg-[#fff5]" : "bg-accent-950 bg-accent-alpha-40"),
            vibrancy: "bg-linear-leonida bg-linear-leonida-alpha-20 " + (isLight.value ? "bg-[#fff5]" : "bg-accent-800 bg-accent-alpha-20"),
            glass:    "bg-linear-leonida bg-linear-leonida-alpha-20 " + (isLight.value ? "bg-[#fff5]" : "bg-accent-800 bg-accent-alpha-20")
        };

        return [table[currentStyling.value] ?? table.normal, isLight.value ? "scheme-only-light" : "scheme-only-dark"];
    });

    const defaultBackground = toRef(() => { 
        switch (theme.value) {
            case "light":
                return lightBackground.value;
            case "dark":
                return darkBackground.value;
            case "leonida":
                return leonidaBackground.value;
            default:
                return lightBackground.value;
        }
    });

    return { currentStyling, isNormalStyling, isMica, isAcrylic, defaultBackground };
}

export function useAccentStyle() {
    const { theme } = useTheme();

    const accentStyle = computed(() => { 
        const config = ConfigStore.config(c => c.config.ui);
        if (!config) return {};

        if (theme.value == "leonida") {
            return {
                "--mofu-accent-color-h": `340deg`,
                "--mofu-accent-color-s": `27%`,
            }    
        }

        return {
            "--mofu-accent-color-h": `${config.accentProfile.hue}deg`,
            "--mofu-accent-color-s": `${config.accentProfile.saturation}%`,
        }
    });

    return { accentStyle }
}