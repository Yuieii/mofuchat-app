<script setup lang="ts">
import { computed, ref, watch } from "vue";
import StreamItem from "@/components/StreamItem.vue";
import { useTheme } from "@/composables";
import { useMofuAppEvents } from "@/stores/events";
import { ConfigStore } from "@/stores/config.ts";

const { isLight, theme, isAccentTheme } = useTheme();

const textColor = computed(() => {
    return isLight.value ? "text-accent-600 fill-accent-600" : "text-white fill-white";;
    
    // const defaultValue = isLight.value ? "text-accent-600 fill-accent-600" : "text-white fill-white";
    // if (isAccentTheme.value) {
    //     return defaultValue;
    // }

    // switch (theme.value) {
    //     case "leonida":
    //         return "text-accent-600 fill-accent-600";
    //     default:
    //         return defaultValue;
    // }
});

const { eventBus } = useMofuAppEvents();

interface StreamState {
    id: string;
    title: string;
    loggedInAs?: string;
    liveSince?: Date;
    viewerCount?: number;
    followers?: number;
    onAir: boolean;
}

const streamStates = ref<StreamState[]>([]);

watch(() => ConfigStore, data => {
    const services = ConfigStore.config(c => c.services);
    if (!services) return;

    const effectiveStates = streamStates.value
        .filter(state => services.find(sv => sv.id === state.id));

    streamStates.value.splice(0, streamStates.value.length, ...effectiveStates);

    const newServices = services.filter(sv => !streamStates.value.find(state => state.id === sv.id));

    streamStates.value.push(...newServices.map(s => ({
        id: s.id,
        title: "",
        viewerCount: 0,
        onAir: false,
    })));

    streamStates.value.sort((a, b) => {
        const idxA = services.findIndex(s => s.id == a.id);
        const idxB = services.findIndex(s => s.id == b.id);
        return idxA - idxB;
    });
}, {
    deep: true,
    immediate: true,
});

eventBus.on("streamInfoUpdate", event => {
    const state = streamStates.value.find(s => s.id === event.service);
    if (!state) {
        console.log(`State for service ${event.service} not found!`);
        return;
    }

    state.title = event.title;
    state.loggedInAs = event.loggedInAs;
    state.liveSince = event.liveSince ? new Date(event.liveSince) : undefined;
    state.viewerCount = event.viewerCount;
    state.followers = event.followers;
    state.onAir = event.onAir;
});

eventBus.on("streamInfoInvalidate", event => {
    const state = streamStates.value.find(s => s.id === event.service);
    if (!state) {
        console.log(`State for service ${event.service} not found!`);
        return;
    }

    state.viewerCount = undefined;
    state.followers = undefined;
    state.title = "";
    state.onAir = false;
});
</script>

<style lang="scss" scoped>
.flip-list-move {
    transition: transform 0.2s ease;
}
</style>

<template>

    <div class="flex flex-col max-h-full min-h-0 overflow-y-auto overscroll-contain">
        <div class="grid grid-cols-[repeat(2,auto)_repeat(1,minmax(auto,100vw))_repeat(5,auto)]">
            <div class="divide-x-1 grid grid-cols-subgrid col-span-8 sticky top-0 backdrop-blur-xl z-1 border-b-1 text-xs bg-[#fff3] border-b-[#0003] dark:bg-accent-600 dark:bg-accent-alpha-60 dark:border-b-[#fff3]">
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">OnAir</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.name") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.title") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.loginState") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.liveDuration") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.viewersCount") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.totalViewersCount") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("general.others") }}</div>
            </div>

            <div class="grid grid-cols-subgrid col-span-8 divide-y-1 gap-y-1 p-1 rounded-b-xl bg-[#fff8] dark:bg-accent-750 dark:bg-accent-alpha-60">
                <TransitionGroup type="transition" name="flip-list">
                    <StreamItem v-for="state in streamStates" :key="state.id" :data="state" />
                </TransitionGroup>
            </div>

        </div>
    </div>
</template>