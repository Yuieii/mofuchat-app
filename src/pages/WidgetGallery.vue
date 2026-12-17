<script setup lang="ts">
import "@/assets/scss/style.scss";
import { Commands } from "@/backend";

import TitleBar from '@/components/TitleBar.vue';
import CollapsedPanel from "@/components/ui/CollapsedPanel.vue";
import VStack from '@/components/ui/view/VStack.vue';
import { onMounted } from "vue";

onMounted(() => {
    Commands.selfWindowAppear();
});
</script>

<template>
    <VStack alignment="leading">
        <TitleBar />

        <CollapsedPanel>
            こんにちは
        </CollapsedPanel>
    </VStack>
</template>