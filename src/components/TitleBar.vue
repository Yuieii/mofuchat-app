<script setup lang="ts">
import { FontAwesome } from "@/components/ui/icons/index.ts";
import { IS_DEV, PRODUCT_NAME } from "@/constants.ts";
import { useTheme } from "@/composables/index.ts";
import { Backend } from "@/backend/index.ts";
import { useRoute } from "vue-router";

import { onMounted, onUnmounted, ref, toRef, useTemplateRef } from "vue";
import ZStack from "./ui/view/ZStack.vue";
import HStack from "./ui/view/HStack.vue";
import DragRegion from "./utilities/DragRegion.vue";
import MofuChatIcon from "./ui/MofuChatIcon.vue";
import Spacer from "./ui/view/Spacer.vue";

const { height, title } = defineProps<{
    height?: number,
    title?: string,
}>();

const route = useRoute();

const leftWrapper = useTemplateRef<HTMLElement>("leftWrapper");
const rightWrapper = useTemplateRef<HTMLElement>("rightWrapper");

const leftWrapperWidth = ref(0);
const rightWrapperWidth = ref(0);

const currentPlatform = Backend.os.platform;

const maximizable = ref(false);
const minimizable = ref(false);

const maximized = ref(false);

const titleBarHeight = (() => { 
    const isMain = route.name === "main"; // Backend.window.label === "main";

    switch (currentPlatform) {
        case "macos":
            return isMain ? "48px" : "35px";
        default:
            return isMain ? "40px" : "30px";
    }
})();

async function toggleMaximize() {
    const window = Backend.window;
    await window.toggleMaximize();
    maximized.value = await window.isMaximized();
}

const { theme, isAccentTheme } = useTheme();

const titleBarClasses = toRef(() => {
    if (isAccentTheme.value) {
        return "bg-accent-600";
    }

    switch (theme.value) {
        case "leonida":
            return "bg-accent-600 bg-linear-leonida bg-linear-leonida-alpha-20";
        default:
            return "bg-accent-600";
    }
});

let mounted = false;

function updateBounds() {
    if (!mounted) return;
    window.requestAnimationFrame(updateBounds);

    const leftElem = leftWrapper.value;
    const rightElem = rightWrapper.value;
    if (!leftElem || !rightElem) return;

    const leftRect = leftElem.getBoundingClientRect();
    leftWrapperWidth.value = leftRect.width;

    const rightRect = rightElem.getBoundingClientRect();
    rightWrapperWidth.value = rightRect.width;

    console.log(leftWrapperWidth.value, rightWrapperWidth.value);
}

onMounted(async () => {
    mounted = true;
    updateBounds();

    const window = Backend.window;
    maximizable.value = await window.isMaximizable();
    minimizable.value = await window.isMinimizable();
    maximized.value = await window.isMaximized();
});

onUnmounted(() => {
    mounted = false;
})
</script>

<template>
    <DragRegion>
        <header data-tauri-drag-region class="shrink-0 flex flex-col fill-white text-white self-stretch" :class="titleBarClasses" >
            <!-- Title bar-->
            <ZStack alignment="topLeading" class="relative flex flex-col items-stretch text-[95%]" :style="{ height: (height && `${height}px`) ?? titleBarHeight }">
                <HStack alignment="center" data-tauri-drag-region class="h-full justify-center"> 
                    <!-- Title bar center, floating on top -->
                    <DragRegion>
                        <div class="flex flex-row gap-2 w-screen items-center grow">
                            <Spacer :style="{ minWidth: `${leftWrapperWidth}px` }" />
                            <span class="opacity-50 text-[85%] leading-[1] text-center font-black">
                                <slot name="title">
                                    <HStack alignment="center" :spacing="3">
                                        <FontAwesome.RoadBarrier v-if="IS_DEV" class="w-5 -my-0.5" />
                                        <HStack alignment="center" :spacing="1">
                                            <MofuChatIcon class="w-4 -my-0.5" />
                                            <span>{{ title ?? PRODUCT_NAME }}</span>
                                        </HStack>
                                        <FontAwesome.RoadBarrier v-if="IS_DEV" class="w-5 -my-0.5" />
                                    </HStack>
                                </slot>
                            </span>
                            <Spacer :style="{ minWidth: `${rightWrapperWidth}px` }"/>
                        </div>
                    </DragRegion>
                </HStack>

                <HStack alignment="center" data-tauri-drag-region class="z-1 h-full w-screen justify-between">
                    <div ref="leftWrapper" data-tauri-drag-region class="flex flex-row px-3 self-stretch items-center gap-2">
                        <!-- Title bar left side -->
                        <div v-if="currentPlatform === 'macos'" data-tauri-drag-region class="opacity-0 flex flex-row items-stretch px-2 bg-green-500">
                            <div class="w-[55px] h-full bg-red-500"></div>
                        </div>

                        <div data-tauri-drag-region class="flex flex-row gap-2">
                            <slot name="left" />
                        </div>
                    </div>

                    <div ref="rightWrapper" data-tauri-drag-region class="flex flex-row h-full self-stretch items-center">
                        <!-- Title bar right side -->
                        <div data-tauri-drag-region class="flex flex-row gap-2 px-3 py-0">
                            <slot name="right" />
                        </div>

                        <div v-if="currentPlatform !== 'macos'" data-tauri-drag-region class="flex flex-row self-stretch items-stretch">
                            <button v-if="minimizable" class="z-1000 flex flex-row items-center justify-center w-11 hover:bg-accent-400 transition" @click="Backend.window.minimize()">
                                <FontAwesome.WindowMinimize class="h-4 fill-white" />
                            </button>
                            <button v-if="maximizable" class="z-1000 flex flex-row items-center justify-center w-11 hover:bg-accent-400 transition" @click="toggleMaximize()">
                                <FontAwesome.WindowRestore v-if="maximized" class="h-4 fill-white" />
                                <FontAwesome.Square v-else class="h-4 fill-white" />
                            </button>
                            <button class="z-1000 flex flex-row items-center justify-center w-11 hover:bg-red-500 transition" @click="Backend.window.close()">
                                <FontAwesome.Xmark class="h-4 fill-white" />
                            </button>
                        </div>
                    </div>
                </HStack>
            </ZStack>

            <div>
                <slot />
            </div>
        </header>
    </DragRegion>
</template>