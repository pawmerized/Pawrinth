<template>
	<StreamerModeNotice v-if="streamerMode" />
	<AccountSocialSettings
		v-else
		:get-blocked-users="get_blocked_users"
		:get-users="getUsers"
		:unblock-user="unblock_user"
	/>
</template>

<script setup lang="ts">
import type { Labrinth } from '@modrinth/api-client'
import { AccountSocialSettings, injectModrinthClient } from '@modrinth/ui'

import StreamerModeNotice from '@/features/plus-privacy/streamer-mode-notice.vue'
import { usePrivacy } from '@/features/plus-privacy/use-privacy'
import { get_blocked_users, unblock_user } from '@/helpers/users'

const client = injectModrinthClient()
const { streamerMode } = usePrivacy()

function getUsers(userIds: string[]): Promise<Labrinth.Users.v2.User[]> {
	return client.labrinth.users_v2.getMultiple(userIds)
}
</script>
