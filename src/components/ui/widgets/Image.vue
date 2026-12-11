<script setup lang="ts">
import { ref, watch } from 'vue';
import ZStack from '../view/ZStack.vue';
import FallbackView from '@/components/FallbackView.vue';
import VStack from '../view/VStack.vue';
import Skeleton from './Skeleton.vue';

const props = defineProps<{
    src?: string;
    alt?: string;
    width?: string;
    height?: string;
    containerClass?: string | string[];
}>();

const { src, alt, width, height } = props;

const loading = ref(true);
const broken = ref(false);

const imageWidth = ref<number | null>(null);
const imageHeight = ref<number | null>(null);

watch(() => props.src, src => {
    if (!src) {
        loading.value = false;
        broken.value = true;
        return;
    }

    loading.value = true;
    broken.value = false;

    const image = new Image();
    image.onerror = () => {
        loading.value = false;
        broken.value = true;
    };
    image.onload = () => {
        loading.value = false;
        imageWidth.value = image.width;
        imageHeight.value = image.height;
    }
    image.src = src;
}, {
    immediate: true
});

function getImageStyle() {
    let w = width;
    let h = height;

    const imgWidth = imageWidth.value;
    const imgHeight = imageHeight.value;

    if (imgWidth && imgHeight) {
        if (typeof w === "undefined" && typeof h !== "undefined") {
            w = `calc(${h} / ${imgHeight}px * ${imgWidth}px)`;
        } else if (typeof w !== "undefined" && typeof h === "undefined") {
            h = `calc(${w} / ${imgWidth}px * ${imgHeight}px)`;
        } else if (typeof w === "undefined" && typeof h === "undefined") {
            w = `${imgWidth}px`;
            h = `${imgHeight}px`;
        }
    }

    return {
        width: w,
        height: h,
    };
}
</script>

<style lang="scss">
.fade-enter-from, .fade-leave-to {
    opacity: 0;
}
.fade-enter-to, .fade-leave-from {
    opacity: 1;
}
.fade-enter-active, .fade-leave-active {
    transition-property: opacity;
    transition-duration: 0.2s;
}
.fade-leave-active {
    position: absolute;
    width: 100%;
    animation: none;
}
</style>

<template>
    <VStack class="w-fit overflow-clip">
        <ZStack alignment="stretch" :class="containerClass" :style="getImageStyle()">
            <Transition name="fade">
                <Skeleton v-if="loading" class="w-4 h-4 max-w-full" :style="getImageStyle()" />
            </Transition>
            <Transition name="fade">
                <div v-if="broken" class="bg-accent-500 bg-accent-alpha-10 p-5 box-border max-w-full">
                    <FallbackView>
                        <VStack>
                            <slot>
                                <span>無法載入圖片</span>
                                <span v-if="alt" class="text-xs">{{ alt }}</span>
                            </slot>
                        </VStack>
                    </FallbackView>
                </div>
            </Transition>
            <Transition name="fade">
                <div v-if="!loading && !broken" class="bg-cover" :style="{
                    ...getImageStyle(),
                    backgroundImage: `url('${src}')`
                }" />
            </Transition>
        </ZStack>
    </VStack>
</template>