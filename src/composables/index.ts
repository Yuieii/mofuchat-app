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
        return true;  // (ConfigStore.config(c => c.config.ui.theme) ?? "accent") === "accent";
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
    const { isLight } = useTheme();
    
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

    const defaultBackground = toRef(() => { 
        const table: Partial<Record<MofuWindowStyles, string>> = {
            normal:   "bg-app-bg bg-(image:--mofu-app-bg-image)",
            mica:     "bg-app-bg-mica bg-(image:--mofu-app-bg-image-mica)",
            acrylic:  "bg-app-bg-acrylic bg-(image:--mofu-app-bg-image-acrylic)",
            vibrancy: "bg-app-bg-vibrancy bg-(image:--mofu-app-bg-image-vibrancy)",
            glass:    "bg-app-bg-glass bg-(image:--mofu-app-bg-image-glass)",
        };

        return [table[currentStyling.value] ?? table.normal];
    });

    return { currentStyling, isNormalStyling, isMica, isAcrylic, defaultBackground };
}

export function useAccentStyle() {
    const accentStyle = computed(() => { 
        const config = ConfigStore.config(c => c.config.ui);
        if (!config) return {};

        return {
            "--mofu-accent-color-h": `${config.accentProfile.hue}deg`,
            "--mofu-accent-color-s": `${config.accentProfile.saturation}%`,
            ...((config.secondaryAccentProfile.enabled && config.theme === "accent") ? {
                "--mofu-subaccent-color-h": `${config.secondaryAccentProfile.hue}deg`,
                "--mofu-subaccent-color-s": `${config.secondaryAccentProfile.saturation}%`,
            } : {
                "--mofu-subaccent-color-h": `${config.accentProfile.hue}deg`,
                "--mofu-subaccent-color-s": `${config.accentProfile.saturation}%`,
            })
        }
    });

    return { accentStyle }
}