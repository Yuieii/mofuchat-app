import { customRef, toRef, watch } from "vue";
import { ConfigStore, MofuWindowStyles } from "../stores/config";

function getDarkMode() {
    // console.log("Query: dark mode:", ConfigStore.data );
    return ConfigStore.data?.config.app.darkMode ?? false;
}

export function useTheme() {
    const isDark = toRef(() => { 
        return getDarkMode();
    });

    const isLight = toRef(() => { 
        return !getDarkMode();
    });

    const theme = toRef(() => {
        return isDark.value ? "dark" : "light";
    });

    return { isDark, isLight, theme };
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

            clearTimeout(timeout);
            timeout = setTimeout(() => {
                value.set(newValue);
                timeout = undefined;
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

            clearTimeout(timeout);
            timeout = setTimeout(() => {
                value = newValue;
                timeout = undefined;
                trigger();
            }, delay);
        }
    }));
}

export function useWindowStyling() {
    const { isDark } = useTheme();
    
    const currentStyling = toRef(() => { 
        // console.log("Query: mofu:", ConfigStore.data );
        return ConfigStore.data?.config.mofu.windowStyle ?? "normal";
    });
    
    const isNormalStyling = toRef(() => {
        const style = currentStyling.value;
        return style == "normal";
    });

    const isMica = toRef(() => currentStyling.value == "mica");

    const isAcrylic = toRef(() => currentStyling.value == "acrylic");

    const lightBackground = toRef(() => {
        const table: Partial<Record<MofuWindowStyles, string>> = {
            normal: "bg-[#fffe]",
            mica: "",
            acrylic: "bg-[#fff8]",
            vibrancy: "bg-[#fff5]",
            glass: "bg-[#fff5]"
        };

        return table[currentStyling.value] ?? table.normal;
    });

    const darkBackground = toRef(() => {
        const table: Partial<Record<MofuWindowStyles, string>> = {
            normal: "bg-accent-900 bg-accent-alpha-95",
            mica: "bg-accent-800 bg-accent-alpha-20",
            acrylic: "bg-accent-800 bg-accent-alpha-70",
            vibrancy: "bg-accent-800 bg-accent-alpha-20",
            glass: "bg-accent-800 bg-accent-alpha-20"
        };

        return table[currentStyling.value] ?? table.normal;
    });

    const defaultBackground = toRef(() => { 
        return isDark.value ? darkBackground.value : lightBackground.value;
    });

    return { currentStyling, isNormalStyling, isMica, isAcrylic, defaultBackground };
}