import { shallowRef } from 'vue'

/** The instance whose server console is open, which `server-console-modal.vue` shows. */
export const serverConsoleFor = shallowRef<{ id: string; name: string } | null>(null)
