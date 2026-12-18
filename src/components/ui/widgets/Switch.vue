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
      class=""
      :class="[
        'self-center', 'inline-flex', 'items-center', 'border-none', 'bg-transparent', 'p-0', 'group',
        'focus:outline-2', 'outline-offset-2', 'outline-accent-300', 'outline-accent-alpha-50', 'rounded-full', 'hover:scale-[1.05]', 'transition',
        ...(disabled ? ['opacity-40'] : ['cursor-pointer'])
      ]"
      :disabled
    >
      <Switch.Track
        class=""
        :class="[
          'relative', 'inline-flex', 'items-center', 'w-10', 'h-5', 'rounded-full', 'backdrop-blur-lg',
          'transition-colors', 'border', 'data-[state=checked]:bg-accent-500', 'data-[state=checked]:border-accent-500',
          'bg-panel-bg-1', 'border-subtle-border-1',
        ]"
      >
        <Switch.Thumb
          :class="[
            'block', 'size-3.5', 'rounded-full', 'bg-white', 'shadow-sm', 'transition-all', 'translate-x-1',
            'data-[state=checked]:translate-x-5.5', 'ease-out',
            'group-active:w-5', 'data-[state=checked]:group-active:translate-x-4'
          ]"
        />
      </Switch.Track>
    </Switch.Root>
</template>