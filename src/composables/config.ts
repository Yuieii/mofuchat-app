import { computed, WritableComputedOptions } from "vue";
import { ConfigModel, ConfigStore, SpeechDictionary } from "@/stores/config";
import { useDebouncedComputed } from "@/composables";

interface GenericConfigRefOptions<T, C, S = T> {
    container: () => C | undefined,
    getFromConfig: (container: C) => S,
    defaultValue: () => T,
    serialize?: (data: NonNullable<T>) => S,
    deserialize?: (data: NonNullable<S>) => T,
    eq?: (a: S, b: S) => boolean,
    onBeforeSet?: (data: T) => void,
    debounce?: boolean | number,
}

type ConfigRefOptions<T, S = T> = Omit<GenericConfigRefOptions<T, ConfigModel, S>, "container">;
type DictRefOptions<T, S = T> = Omit<GenericConfigRefOptions<T, SpeechDictionary, S>, "container">;

function makeGenericConfigRef<T, C, S = T>(options: GenericConfigRefOptions<T, C, S>) {
    const { container, getFromConfig, defaultValue } = options;
    // @ts-ignore
    const serialize: (data: T) => S = options.serialize ?? (v => v);
    // @ts-ignore
    const deserialize: (data: S) => T = options.deserialize ?? (v => v);
    const onBeforeSet = options.onBeforeSet ?? (_ => { });
    const eq = options.eq ?? ((a, b) => a === b);
    const debounced = (typeof options.debounce === "boolean" && options.debounce) || typeof options.debounce === "number";
   
    const refOptions: WritableComputedOptions<T> = {
        get() {
            const value = ConfigStore.proxyGeneric(container, getFromConfig).value;// ConfigStore.config(getFromConfig);
            return typeof value !== "undefined" ? deserialize(value) : defaultValue();
        },
        set(value) {
            if (typeof value === "undefined") return;

            const data = ConfigStore.proxyGeneric(container, getFromConfig);
            if (typeof data.value === "undefined") return;

            onBeforeSet(value);

            const oldValue = data.value;
            const serialized = serialize(value);
            data.value = serialized;
            if (!eq(oldValue, serialized)) {
                ConfigStore.saveConfig();
            }
        }
    };

    const debounce = (() => {
        if (typeof options.debounce !== "number") return 500;
        return options.debounce <= 0 ? 500 : options.debounce;
    })();
    return debounced ? useDebouncedComputed(refOptions, debounce) : computed(refOptions);
}

export function makeConfigRef<T, S = T>(options: ConfigRefOptions<T, S>) {
    return makeGenericConfigRef({
        ...options,
        container: () => ConfigStore.data?.config
    });
}

export function useDevMode() {
    const devMode = makeConfigRef({
        getFromConfig(c) {
            return c.config.app.developerMode;
        },
        defaultValue() {
            return false;
        }
    });

    return {
        devMode: computed(() => devMode.value)
    };
}

export function makeDictRef<T, S = T>(options: DictRefOptions<T, S>) {
    return makeGenericConfigRef({
        ...options,
        container: () => ConfigStore.data?.speechDict
    });
}