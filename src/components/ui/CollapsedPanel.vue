<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, useTemplateRef } from "vue";
import { FontAwesome } from "../ui/icons/index.ts";
import { AppTooltip } from "../ui/tooltip/index.ts";
import VStack from "./view/VStack.vue";
import HStack from "./view/HStack.vue";

const { label } = defineProps<{
    label?: string;
}>();

const model = defineModel<boolean>();

const innerCollapsed = ref(true);

const collapsed = computed({
    get() {
        return typeof model.value === "boolean" ? !model.value : innerCollapsed.value;
    },
    set(value) {
        model.value = !value;
        innerCollapsed.value = value;
    }
});

const element = useTemplateRef<HTMLElement>("el");
const containerElement = useTemplateRef<HTMLElement>("container");

let mounted = false;
function update() {
    if (!mounted) return;
    requestAnimationFrame(update);

    const elem = element.value;
    if (!elem) return;

    const container = containerElement.value;
    if (!container) return;

    const { width, height } = container.getBoundingClientRect();
    elem.attributeStyleMap.set("--mofu-container-width", `${width}px`);
    elem.attributeStyleMap.set("--mofu-container-height", `${height}px`);
}

onMounted(() => {
    mounted = true;
    update()
});

onUnmounted(() => {
    mounted = false;
});
</script>

<style lang="scss" scoped>
.collapsed-view-enter-from, .collapsed-view-leave-to {
    opacity: 0;
    padding: 0;
    // width: 0;
    height: 0;
}
.collapsed-view-enter-from {
    // transform: translateX(-60px);
}
.collapsed-view-leave-to {
    // transform: translateX(-60px);
}
.collapsed-view-enter-to, .collapsed-view-leave-from {
    opacity: 1;
    // width: var(--mofu-container-width, auto);
    height: var(--mofu-container-height, auto);
    transform: none;
}
.collapsed-view-move, .collapsed-view-enter-active, .collapsed-view-leave-active {
    transition: all 0.3s;
    transition-timing-function: cubic-bezier(.06,.83,.42,.99)
}
</style>

<template>
    <VStack class="text-sm border border-accent-300 dark:border-accent-400 bg-accent-100 dark:bg-accent-700 fill-accent-500 text-accent-500 dark:fill-accent-200 dark:text-accent-200 m-1 rounded-xl overflow-clip">
        <HStack alignment="center" :spacing="2" class="select-none z-2 justify-between px-3 py-1.5 cursor-pointer" @click="collapsed = !collapsed">
            <slot name="label">
                <span>{{ label }}</span>
            </slot>
            <FontAwesome.ChevronDown class="h-4 transition" :class="!collapsed ? 'rotate-180' : 'rotate-0'" />
        </HStack>

        <div class="relative">
            <Transition name="collapsed-view">
                <div v-if="!collapsed" ref="el" class="text-nowrap">
                    <div class="flex flex-row w-full! bg-[#fff8] dark:bg-accent-950 dark:bg-accent-alpha-50">
                        <div class="flex flex-col w-full">
                            <div ref="container">
                                <slot />
                            </div>
                        </div>
                    </div>
                </div>
            </Transition>
        </div>
    </VStack>
</template>
