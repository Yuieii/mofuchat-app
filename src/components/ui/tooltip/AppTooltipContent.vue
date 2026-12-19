<script setup lang="ts">
import { Tooltip } from "@vuetify/v0";
import { ComponentPublicInstance, onMounted, useTemplateRef } from "vue";

const content = useTemplateRef<ComponentPublicInstance>("content");
onMounted(() => {
    // Ugly hack because setting the prop does not let me do this
    content.value?.$el.setAttribute("popover", "hint");
});
</script>

<template>
    <Tooltip.Content ref="content" v-bind="$attrs" class="mf-menu-surface bg-transparent">
        <div class="rounded-md px-[0.5em] py-1.5 leading-[1] text-[13px] bg-[#111c] text-white fill-white m-2 drop-shadow-[0_0_0.2em] drop-shadow-accent-500">
            <slot />
        </div>
    </Tooltip.Content>
</template>