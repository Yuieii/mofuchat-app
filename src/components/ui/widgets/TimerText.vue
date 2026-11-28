<script setup lang="ts">
import { computed, onUnmounted, ref } from "vue";

const { sinceTime } = defineProps<{
    sinceTime?: Date
}>();

const fallbackDate = new Date(Date.now());

const duration = ref(0);

const timerText = computed(() => {
    const sec = `${Math.floor(duration.value) % 60}`.padStart(2, "0");
    const min = `${Math.floor(duration.value / 60) % 60}`.padStart(2, "0");
    const hr = `${Math.floor(duration.value / 60 / 60) % 60}`.padStart(2, "0");
    return `${hr}:${min}:${sec}`;
})

const interval = setInterval(() => {
    const since = sinceTime ?? fallbackDate;
    const delta = Date.now() - since.valueOf();
    duration.value = delta / 1000;
}, 500);

onUnmounted(() => {
    clearInterval(interval);
});
</script>

<template>
    {{ timerText }}
</template>