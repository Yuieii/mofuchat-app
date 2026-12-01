<script setup lang="ts">
import { Switch } from "@vuetify/v0";
import { useTheme } from "@/composables";

const { isLight } = useTheme();

const { disabled } = defineProps<{
  disabled?: boolean
}>();

const model = defineModel<boolean>({
    default: false
});
</script>

<template>
    <Switch.Root
      v-model="model"
      class="inline-flex items-center border-none bg-transparent p-0 focus:outline-2 outline-offset-2 outline-accent-300 outline-accent-alpha-50 rounded-full hover:scale-[1.05] transition"
      :class="disabled ? 'opacity-40' : 'cursor-pointer'"
      :disabled
    >
      <Switch.Track
        class="relative inline-flex items-center w-10 h-5 rounded-full backdrop-blur-lg transition-colors border  box-content data-[state=checked]:bg-accent-500 data-[state=checked]:border-accent-500"
        :class="isLight ? 'bg-accent-50 border-accent-150' : 'bg-accent-750 border-accent-650'"
      >
        <Switch.Thumb
          class="block size-3.5 rounded-full bg-white shadow-sm transition-transform translate-x-1 data-[state=checked]:translate-x-5.5"
        />
      </Switch.Track>
    </Switch.Root>
</template>