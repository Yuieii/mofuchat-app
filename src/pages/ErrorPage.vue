<script setup lang="ts">
import { Commands } from '@/backend';
import FallbackView from '@/components/FallbackView.vue';
import TitleBar from '@/components/TitleBar.vue';
import { Log } from '@/logging';
import { onMounted, onUnmounted } from 'vue';

let timeout = setTimeout(() => { }, 0);

onUnmounted(() => {
    clearTimeout(timeout);
})

onMounted(() => {
    timeout = setTimeout(() => Commands.selfWindowAppear(), 500);
});
</script>

<template>
    <TitleBar title="錯誤"></TitleBar>
    <FallbackView />
</template>