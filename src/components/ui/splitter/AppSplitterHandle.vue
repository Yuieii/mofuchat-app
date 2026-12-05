<script setup lang="ts">
import { Splitter } from "@vuetify/v0";
import { Contexts } from "@/context";
import { inject } from "vue";

const { orientation } = defineProps<{
    orientation?: "vertical" | "horizontal"
}>();

const contextOrientation = inject(Contexts.splitterOrientation);

function getClasses() {
    const defaults = "flex flex-col opacity-50 justify-center items-center p-[3px] bg-accent-200 group hover:bg-accent-300 active:bg-accent-400".split(" ");
    const _orientation = orientation ?? contextOrientation?.value;

    // Using negative margin, so we don't occupy the space of flex container, yet capable of receiving mouse events
    switch (_orientation) {
        case "vertical":
            defaults.push("-my-[6px]");
            break;

        case "horizontal":
            defaults.push("-mx-[6px]", "h-full");
            break;
    }

    return defaults.join(" ");
}

function getClassesInner() {
    const defaults = ["bg-accent-400", "group-hover:bg-white", "group-active:bg-white"];
    const _orientation = orientation ?? contextOrientation?.value;

    switch (_orientation) {
        case "vertical":
            defaults.push("w-10", "h-[2px]");
            break;

        case "horizontal":
            defaults.push("h-10", "w-[2px]");
            break;
    }

    return defaults.join(" ");    
}
</script>

<template>
    <Splitter.Handle class="z-1000 opacity-0" v-bind="$attrs">
        <div :class="getClasses()">
            <div :class="getClassesInner()"></div>
        </div>
    </Splitter.Handle>
</template>