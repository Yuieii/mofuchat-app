import { customRef } from "vue";

export const PRODUCT_NAME = "MofuChat";

export const IS_PRODUCTION = import.meta.env.PROD;
export const IS_DEV = import.meta.env.DEV;

// @ts-ignore
import buildInfo from "@/build.json";
import { Backend } from "./backend";

let doTrigger: (() => void) | undefined;
let doTriggerApp: (() => void) | undefined;
let innerVersion = `v${buildInfo.version}`;

let appVersion = innerVersion;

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

const appver = customRef((track, trigger) => {
    doTriggerApp = trigger;

    return {
        get() {
            track();
            return appVersion;
        },
        set(value) {
            
        }
    }
});

export function productVersion() {
    return version.value;
}

export function releaseVersion() {
    return appver.value;
}

(async () => { 
    appVersion = "v" + await Backend.appVersion();
    doTriggerApp && doTriggerApp();
})();

if (import.meta.hot) {
    import.meta.hot.accept("@/build.json", buildInfo => { 
        innerVersion = `v${buildInfo!.version}`;
        doTrigger && doTrigger();
    });
}