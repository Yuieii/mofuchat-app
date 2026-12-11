<script setup lang="ts">
import "@/assets/scss/style.scss";

import TitleBar from '@/components/TitleBar.vue';
import CollapsedPanel from "@/components/ui/CollapsedPanel.vue";
import VStack from '@/components/ui/view/VStack.vue';
</script>

<template>
    <VStack alignment="leading">
        <TitleBar />

        <CollapsedPanel>
            こんにちは
        </CollapsedPanel>
    </VStack>
</template>