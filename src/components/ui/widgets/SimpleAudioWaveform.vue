<script setup lang="ts">
import { onMounted, onUnmounted, ref, useTemplateRef, watch, withCtx } from 'vue';

const props = defineProps<{
    buffer?: ArrayBuffer,
    since?: number,
}>();

const { buffer, since } = props;

const wrapperElement = useTemplateRef<HTMLElement>("wrapper");

let mounted = false;
const count = ref(0);

const audioContext = new AudioContext();
const audioBuffer = ref<AudioBuffer | null>(null);

const now = ref(performance.now());

watch(() => props.buffer, async buffer => {
    if (!buffer) {
        console.log("buffer is null!");
        return;
    }
    audioBuffer.value = await audioContext.decodeAudioData(buffer);
    console.log("Parsed!!!!!");
}, {
    immediate: true
});

function calcSampleCount() {
    if (!mounted) return;
    window.requestAnimationFrame(calcSampleCount);

    now.value = performance.now();

    const elem = wrapperElement.value;
    if (!elem) return;

    const width = elem.getBoundingClientRect().width;
    const result = Math.ceil(width / 8);

    if (count.value != result) {
        count.value = result;
    }
}

function getSample(idx: number): number {
    const sampled = (() => {
        const buffer = audioBuffer.value;
        if (!buffer) return Math.abs(Math.sin((idx / count.value) * 2 * Math.PI));

        const channel = buffer.getChannelData(0);
        const section = channel.length / count.value;
        const sampleIndex = Math.round(idx * section);

        const raw = Math.abs(channel[sampleIndex]);
        return Math.pow(raw, 0.2);
    })();
    
    return Math.max(0.1, sampled);
}

function getProgress() {
    const since = props.since;
    console.log("A",  since);
    if (typeof since === "undefined") return 1;

    const buffer = audioBuffer.value;
    if (!buffer) return 1;
    
    const length = buffer.length / buffer.sampleRate;
    return ((now.value - since) / 1000) / length;
}

onMounted(() => {
    mounted = true;
    calcSampleCount();
});

onUnmounted(() => {
    mounted = false;
});
</script>

<template>
    <div ref="wrapper" class="flex flex-row h-10 items-center justify-between">
        <div v-for="_, idx in Array.from({ length: count })"
            class="w-1 bg-accent-500 rounded-full"
            :style="{
                height: `calc(${getSample(idx)} * 100%)`,
                opacity: `${getProgress() >= (idx / count) ? '1' : '0.5'}`,
            }" />
    </div>
</template>