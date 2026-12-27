<script setup lang="ts">
import { createCalendar } from "@vuetify/v0";
import { V0PlainDateAdapter } from "@vuetify/v0";
import HStack from "../view/HStack.vue";
import { FontAwesome } from "../icons";
import { AppPopover } from "../popover";
import { computed } from "vue";
import VStack from "../view/VStack.vue";
import Spacer from "../view/Spacer.vue";
import CommonInputContainer from "./CommonInputContainer.vue";
import Button from "./Button.vue";
import { watch } from "vue";

const modelValue = defineModel<Date>();

const calendar = createCalendar({
    adapter: new V0PlainDateAdapter(),
    min: "2020-01-01",
    mode: "single",
    mandatory: true,
});

calendar.selectToday();

const weekdays = computed(() => [
    "sun", "mon", "tue", "wed", "thu", "fri", "sat"
].map(k => `components.datePicker.weekdays.${k}`));

const month = calendar.month;
const weeks = computed(() => month.value.weeks);

watch(() => modelValue.value, () => {
    if (modelValue.value) {
        const iso = new Date(modelValue.value.valueOf() - modelValue.value.getTimezoneOffset() * 60 * 1000).toISOString();
        const newIso = iso.split("T")[0];
        selectDay(newIso);
    } else {
        calendar.selectToday();
    }
}, {
    immediate: true
});

function selectDay(iso: string) {
    const newDate = new Date(iso);
    if (modelValue.value?.valueOf() != newDate.valueOf()) {
        modelValue.value = newDate;
    }
    
    calendar.select(iso);
}
</script>

<template>
    <CommonInputContainer>
        <HStack alignment="center" class="px-3 py-1.5">
            <span class="grow">{{ calendar.value.value?.toString() }}</span>
            <AppPopover.Root>
                <AppPopover.Activator>
                    <div class="-m-2 -mr-3 p-2 hover:bg-subtle-bg-2 transition cursor-pointer">
                        <FontAwesome.CalendarDay class="w-4" />
                    </div>
                </AppPopover.Activator>
                <AppPopover.Content position-area="bottom">
                    <VStack>
                        <HStack alignment="center" class="bg-titlebar-bg text-titlebar-text fill-titlebar-text">
                            <button :disabled="calendar.isFirst.value" @click="calendar.step(-12)" class="px-3 py-2 disabled:opacity-50 enabled:cursor-pointer transition enabled:hover:bg-titlebar-button-hover-bg">
                                <FontAwesome.AnglesLeft class="w-5" />
                            </button>
                            <button :disabled="calendar.isFirst.value" @click="calendar.prev()" class="px-3 py-2 disabled:opacity-50 enabled:cursor-pointer transition enabled:hover:bg-titlebar-button-hover-bg">
                                <FontAwesome.ChevronLeft class="w-5" />
                            </button>
                            <Spacer />
                            <div>{{ month.anchor }}</div>
                            <Spacer />
                            <button :disabled="calendar.isLast.value" @click="calendar.next()" class="px-3 py-2 disabled:opacity-50 enabled:cursor-pointer transition enabled:hover:bg-titlebar-button-hover-bg">
                                <FontAwesome.ChevronRight class="w-5" />
                            </button>
                            <button :disabled="calendar.isLast.value" @click="calendar.step(12)" class="px-3 py-2 disabled:opacity-50 enabled:cursor-pointer transition enabled:hover:bg-titlebar-button-hover-bg">
                                <FontAwesome.AnglesRight class="w-5" />
                            </button>
                        </HStack>
                        <div class="grid grid-cols-7 gap-2">
                            <div class="grid grid-cols-subgrid col-span-7 bg-subtle-bg-3 px-2">
                                <VStack alignment="center" class="text-xs text-app-text py-1" v-for="weekday in weekdays">
                                    {{ $t(weekday) }}
                                </VStack>
                            </div>
                        </div>
                        <div class="grid grid-cols-7 gap-2 p-2">
                            <div v-for="week in weeks" class="grid grid-cols-subgrid col-span-7">
                                <div v-for="day in week">
                                    <button 
                                        :disabled="day.outside" 
                                        class="flex flex-col items-center justify-center rounded-full size-8 text-xs enabled:cursor-pointer disabled:opacity-30 enabled:hover:scale-[1.05] transition"
                                        :class="[
                                            ...(day.selected ? ['bg-app-subtext', 'text-app-text-inv'] :
                                                day.today ? ['bg-subtle-bg-4', 'text-app-subtext'] : ['bg-subtle-bg-2', 'text-app-subtext'])
                                        ]"
                                        @click="selectDay(day.iso)">
                                        {{ day.day }}
                                    </button>
                                </div>
                            </div>
                        </div>
                        <VStack alignment="center" class="p-2 pt-0">
                            <Button @click="calendar.selectToday()">今天</Button>
                        </VStack>
                    </VStack>
                </AppPopover.Content>
            </AppPopover.Root>
        </HStack>
    </CommonInputContainer>
</template>