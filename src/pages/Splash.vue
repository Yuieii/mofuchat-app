<script setup lang="ts">
import "@/assets/scss/style.scss";
import { Commands } from "@/backend";
import { FontAwesome } from "@/components/ui/icons";
import MofuChatBrand from "@/components/ui/MofuChatBrand.vue";
import HStack from "@/components/ui/view/HStack.vue";
import VStack from "@/components/ui/view/VStack.vue";
import ZStack from "@/components/ui/view/ZStack.vue";
import { ConfigStore } from "@/stores/config";
import { Utils } from "@/utils";
import { computed, ref } from "vue";
import { onMounted } from "vue";

const transitionClass = ref<string[]>([]);
let timeout = setTimeout(() => { }, 0);

const accentStyle = computed(() => { 
    const config = ConfigStore.config(c => c.config.ui);
    if (!config) return {};

    return {
        "--mofu-accent-color-h": `${config.accentProfile.hue}deg`,
        "--mofu-accent-color-s": `${config.accentProfile.saturation}%`,
    }
});

Commands.selfWindowAppear();

onMounted(async () => {
    await ConfigStore.loadConfig();

    transitionClass.value = ["mofu-color-transition"];

    clearTimeout(timeout);
    timeout = setTimeout(() => { 
        transitionClass.value = [];
    }, 600);

    const styles = accentStyle.value;
    for (const key in styles) {
        // @ts-ignore
        document.documentElement.attributeStyleMap.set(key, styles[key]);
    }
});
</script>

<template>
    <VStack alignment="center"
        class="w-screen h-screen max-w-screen max-h-screen overflow-clip min-h-0 min-w-0 overscroll-none bg-accent-550 justify-center"
        :class="[...transitionClass]">
        <ZStack alignment="center">
            <HStack alignment="center" class="animate-pulse">
                <MofuChatBrand class="fill-white text-white text-[2.4em] opacity-60" />
            </HStack>
            <VStack alignment="center" class="h-45">
                <HStack grow alignment="bottom">
                    <HStack alignment="center" :spacing="2">
                        <FontAwesome.CircleNotch class="size-5 fill-accent-400 animate-spin" />
                        <span class="text-accent-400 text-sm">載入中</span>
                    </HStack>
                </HStack>
            </VStack>
        </ZStack>
    </VStack>
</template>