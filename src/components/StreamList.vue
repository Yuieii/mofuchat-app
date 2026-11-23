<script setup lang="ts">
import { computed, ref } from 'vue';
import ServiceItem from './ServiceItem.vue';
import StreamItem from './StreamItem.vue';
import { useTheme } from '../composables/index.ts';

const { isLight } = useTheme();

const list = ref([0].map(c => { 
  return { n: c };
}));

const textColor = computed(() => isLight.value ? "text-accent-600" : "text-accent-200");
</script>

<style lang="scss" scoped>
.flip-list-move {
    transition: transform 0.6s ease;
}
</style>

<template>

    <div class="flex flex-col max-h-full min-h-0 overflow-y-auto overscroll-contain">
        <div class="grid grid-cols-[repeat(2,auto)_repeat(1,minmax(auto,100vw))_repeat(5,auto)]">
            <div class="divide-x-1 grid grid-cols-subgrid col-span-8 sticky top-0 backdrop-blur-xl z-1 border-b-1 text-xs"
            :class="isLight ? 'bg-[#fff3] border-b-[#0003]' : 'bg-[#0003] border-b-[#fff3]'">
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">OnAir</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.name") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.title") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.loginState") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.liveDuration") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.viewersCount") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("services.fields.totalViewersCount") }}</div>
                <div class="border-[#0001] flex flex-row justify-center items-center py-[0.6em] px-3 opacity-50" :class="textColor">{{ $t("general.others") }}</div>
            </div>

            <div class="grid grid-cols-subgrid col-span-8 divide-y-1 gap-y-1 p-1" :class="isLight ? 'bg-[#fff8]' : 'bg-[#0008]'">
                <TransitionGroup type="transition" name="flip-list">
                    <StreamItem v-for="i in list" :key="i.n" />
                </TransitionGroup>
            </div>

        </div>
    </div>
</template>