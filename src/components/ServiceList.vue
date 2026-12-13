<script setup lang="ts">
import { ConfigStore, Service } from "@/stores/config.ts";
import { Backend } from "@/backend";

import { computed, onBeforeUnmount, toRef, useTemplateRef } from "vue";
import ServiceItem from "@/components/ServiceItem.vue";
import { isNull, useDragDrop } from "@vuetify/v0";
import { useTheme } from "@/composables/index.ts";
import { FontAwesome } from "@/components/ui/icons/index.ts";
import VStack from "./ui/view/VStack.vue";
import HStack from "./ui/view/HStack.vue";

type Item = Service;
type Kinds = { type: "item", value: Item };

const { services } = defineProps<{
    services: Service[]
}>();

async function openUrlHelp() {
    await Backend.openUrl("https://onecomme.com/docs/guide/urls/");
}

const wrap = useTemplateRef<HTMLElement>("wrap");
const el = useTemplateRef<HTMLElement>("el");
const dnd = useDragDrop<Kinds>();
const zone = dnd.zones.register({
    el,
    accept: ["item"],
    orientation: "vertical",

    async onDrop(drag, position) {
        const list = services ?? [];
        const fromIndex = list.findIndex(c => c.id === drag.value.id);
        if (fromIndex === -1) return;

        const toIndex = position.index ?? 0;
        const item = list[fromIndex];

        list.splice(fromIndex, 1);
        list.splice(toIndex + (fromIndex < toIndex ? -1 : 0), 0, item);
        await ConfigStore.saveConfig();
    }
});

const indicatorStyle = toRef(() => { 
    const ind = zone.indicator.value;
    const element = wrap.value;
    if (isNull(ind) || isNull(element)) return undefined;

    const rect = element.getBoundingClientRect();
    const y = ind.edge === "before" ? (ind.rect.top - rect.top) : (ind.rect.bottom - rect.top);

    return {
        top: `${y}px`,
        left: `${0}px`,
        width: `${ind.rect.width}px`,
    };
});

const { isLight, theme, isAccentTheme } = useTheme();

const textColor = computed(() => {
    return isLight.value ? "text-accent-600 fill-accent-600" : "text-white fill-white";
    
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

onBeforeUnmount(() => zone.unregister());
</script>

<style lang="scss" scoped>
.flip-list-move {
    transition: transform 0.2s ease;
}

.flip-list-enter-from, .flip-list-leave-to {
    opacity: 0;
    height: 0;
    transform: translateX(-6px);
}

.flip-list-enter-to, .flip-list-leave-from {
    height: fit-content;
}

.flip-list-enter-active, .flip-list-leave-active {
    overflow: hidden;
    transition: all 0.2s ease;
}
</style>

<template>
    <VStack class="shrink! max-h-full min-h-0 overflow-y-auto">
        <div ref="wrap" class="relative grid grid-cols-[1fr_3fr_repeat(5,auto)]">
            <div class="divide-x-1 *:border-[#0001] grid grid-cols-subgrid col-span-7 sticky top-0 backdrop-blur-xl z-1 border-b-1 border-b-[#0003] bg-[#fff3] dark:bg-accent-600 dark:bg-accent-alpha-60">
                <HStack alignment="center" :spacing="1" class="justify-center py-[0.7em] px-3 leading-[1] text-xs opacity-50" :class="textColor">{{ $t("services.fields.name") }}</HStack>
                <HStack alignment="center" :spacing="1" class="justify-center py-[0.7em] px-3 leading-[1] text-xs opacity-50 cursor-pointer" :class="textColor" @click="openUrlHelp()">
                    <span>{{ $t("services.fields.url") }}</span>
                    <FontAwesome.CircleQuestion class="h-4" />
                </HStack>
                <HStack alignment="center" :spacing="1" class="justify-center py-[0.7em] px-3 leading-[1] text-xs opacity-50" :class="textColor">{{ $t("services.fields.speech") }}</HStack>
                <!-- <HStack alignment="center" :spacing="1" class="justify-center py-[0.7em] px-3 leading-[1] text-xs opacity-50" :class="textColor">{{ $t("services.fields.persist") }}</HStack> -->
                <HStack alignment="center" :spacing="1" class="justify-center py-[0.7em] px-3 leading-[1] text-xs opacity-50" :class="textColor">{{ $t("services.fields.export") }}</HStack>
                <HStack alignment="center" :spacing="1" class="justify-center py-[0.7em] px-3 leading-[1] text-xs opacity-50" :class="textColor">{{ $t("services.fields.connect") }}</HStack>
                <HStack alignment="center" :spacing="1" class="justify-center py-[0.7em] px-3 leading-[1] text-xs opacity-50" :class="textColor"></HStack>
            </div>

            <div
                ref="el"
                class="grid grid-cols-subgrid col-span-7 divide-y-1 gap-y-1 p-1 rounded-b-xl bg-[#fff8] dark:bg-accent-900 dark:bg-accent-alpha-30">
                <TransitionGroup type="transition" name="flip-list">
                    <ServiceItem v-for="i in (services ?? [])" :key="i.id" :dnd :item="i" />
                </TransitionGroup>
            </div>

            <div v-if="zone.indicator.value" class="absolute z-10 h-1 transition-[top] rounded-full bg-accent-500" :style="indicatorStyle"></div>
        </div>
    </VStack>
</template>