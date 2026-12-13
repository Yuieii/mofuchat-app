<script setup lang="ts">
import { MofuEvent, MofuEventTypeLookup } from "@/stores/events";
import { ConfigStore, Service } from "@/stores/config.ts";

import { h, VNode } from "vue";
import EventConnection from "./EventConnection.vue";
import EventCommentCreated from "./EventCommentCreated.vue";
import EventRequireSignIn from "./EventRequireSignIn.vue";
import { useI18n } from "vue-i18n";

const { t } = useI18n();

const { event, canDeleteComment } = defineProps<{
    event: MofuEvent,
    canDeleteComment?: boolean,
}>();

function getService(id: string): Service | undefined {
    return ConfigStore.config(c => c.services.find(s => s.id == id));
}

function assumeKnownKey<K extends string>(event: MofuEvent<K>): MofuEvent<keyof MofuEventTypeLookup> {
    // @ts-ignore;
    return event;
}

function getServiceName(id: string): string {
    return getService(id)?.name ?? t("events.unknownService");
}

function renderEvent<K extends string>(ev: MofuEvent<K>): VNode | null {
    const event = assumeKnownKey(ev);
    switch (event.event) {
        case "serviceConnected":
            return h(EventConnection, {
                class: "bg-lime-200! text-lime-700! fill-lime-700!"
            }, () => t("events.connected", [getServiceName(event.data.id)]));

        case "serviceDisconnected":
            return h(EventConnection, {
                class: "bg-rose-200! text-rose-700! fill-rose-700!"
            }, () => t("events.disconnected", [getServiceName(event.data.id)]));

        case "serviceDeactivated":
            return h(EventConnection, {
                class: "bg-accent-200! text-accent-700! fill-accent-700!"
            }, () => t("events.deactivated", [getServiceName(event.data.id)]));

        case "commentCreated":
            return h(EventCommentCreated, {
                comment: event.data,
                canDeleteComment: canDeleteComment ?? true,
                class: "text-sm"
            });

        case "requiresSignIn":
            return h(EventRequireSignIn, {
                data: event.data
            });

        // case "commentCleared":
        //     return h(EventConnection, {
        //         class: "bg-gray-200! text-gray-700! fill-gray-700! items-center gap-2"
        //     }, () => "已清空留言。");

        default:
            return h(EventConnection, {
                class: "bg-gray-200! text-gray-700! fill-gray-700! items-center gap-2"
            }, () => [
                h("span", () => "未知事件。"),
                h("code", { class: "opacity-50 text-xs font-monospace bg-[#0002] px-1 mt-0.5 pt-0.5 rounded-sm border border-[#0003]" }, () => `event: "${ev.event}"`)
            ]);
    }
}
</script>

<template>
    <template v-if="true">
        <component v-bind="$attrs" :is="() => renderEvent(event)" />
    </template>
</template>