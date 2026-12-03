import { customRef } from "vue";

export const PRODUCT_NAME = "MofuChat";

// @ts-ignore
import buildInfo from "@/build.json";

let doTrigger: (() => void) | undefined;
let innerVersion = `v${buildInfo.version}`;

const version = customRef((track, trigger) => {
    doTrigger = trigger;

    return {
        get() {
            track();
            return innerVersion;
        },
        set(value) {
            
        }
    }
});

export function productVersion() {
    return version.value;
}

if (import.meta.hot) {
    import.meta.hot.accept("@/build.json", buildInfo => { 
        innerVersion = `v${buildInfo!.version}`;
        doTrigger && doTrigger();
    });
}