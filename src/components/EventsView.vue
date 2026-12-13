<script setup lang="ts">
import type { MofuEvent } from "@/stores/events/index.ts";

import { Virtualizer } from "@vuetify/v0";
import EventRenderer from "@/components/events/EventRenderer.vue";
import FallbackView from "@/components/FallbackView.vue";
import { computed, provide, toRaw } from "vue";
import { Contexts } from "@/context";

const { items, canDeleteComment } = defineProps<{
    items: (MofuEvent & { key: string })[],
    canDeleteComment?: boolean,
}>();

const canDelete = computed(() => typeof canDeleteComment === "boolean" ? canDeleteComment : true);

const emit = defineEmits<{
    (e: "bottom"): void;
}>();

provide(Contexts.events, () => items);

let hasBottomReachedBefore = false;

function bottomReached(distance: number) {
    if (!hasBottomReachedBefore) {
        hasBottomReachedBefore = true;
        setTimeout(() => {
            hasBottomReachedBefore = false;
        }, 1000);
        
        emit("bottom");
    }
}
</script>

<style lang="scss" scoped>
.mofu-event-enter-from, .mofu-event-leave-to {
    opacity: 0;
    transform: translateX(-60px);
}
.mofu-event-enter-to, .mofu-event-leave-from {
    opacity: 1;
    transform: none;
}
.mofu-event-enter-active, .mofu-event-leave-active {
    transition: transform 0.3s, opacity 0.3s;
    transition-timing-function: cubic-bezier(.06,.83,.42,.99);
}
</style>

<template>
    <div class="w-full h-full overflow-hidden">
        <Virtualizer.Root v-if="items.length > 0" class="outline-none" :style="{ height: '100%' }" :items v-slot="{ items: vItems }" direction="reverse" @bottom="d => bottomReached(d)">
            <Virtualizer.Spacer />
                <Virtualizer.Item
                    v-for="item in vItems"
                    :key="item.raw.key"
                    :index="item.index">
                    <EventRenderer :event="toRaw(item.raw)" :can-delete-comment="canDelete" />
                </Virtualizer.Item>
            <Virtualizer.Spacer edge="end" />
        </Virtualizer.Root>
        <FallbackView v-else />
    </div>

    <!-- <div class="flex flex-col-reverse">
        <TransitionGroup name="mofu-event">
            <EventRenderer v-for="event in EventStore.events" :key="event.key" :event />
        </TransitionGroup>
    </div> -->
</template>