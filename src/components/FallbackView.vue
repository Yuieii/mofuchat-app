<script setup lang="ts">
import { onMounted, ref, toRef } from "vue";
import { FontAwesome } from "@/components/ui/icons";
import { useTheme } from "@/composables";

const random = ref(0);
const { isLight } = useTheme();

const component = toRef(() => random.value > 0.05 ? FontAwesome.Ghost : FontAwesome.Poo);

onMounted(() => {
    random.value = Math.random();
})
</script>

<template>
    <div class="flex flex-col justify-center items-center h-full w-full overflow-hidden">
        <div class="flex flex-col gap-1 items-center"
            :class="isLight ? 'text-accent-600 fill-accent-600' : 'text-accent-400 fill-accent-400'">
            <component :is="component" class="h-16 transition duration-300 opacity-30 hover:scale-[1.1] active:scale-[1] active:opacity-50" @click="random = Math.random();" />
            <span class="text-sm leading-[1.4] text-center opacity-30">
                <slot>{{ $t("general.emptyFallback") }}</slot>
            </span>
        </div>
    </div>
</template>