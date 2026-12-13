import type { ComputedRef, InjectionKey, Ref } from "vue";
import { MofuEvent } from "./stores/events";

const splitterOrientation: InjectionKey<Ref<"vertical" | "horizontal">> = Symbol("mofu.splitter.orientation");
const events: InjectionKey<() => MofuEvent[]> = Symbol("mofu.events");

export const Contexts = {
    splitterOrientation,
    events,
};