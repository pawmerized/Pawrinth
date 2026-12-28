/**
 * All theseus API calls return serialized values (both return values and errors);
 * So, for example, addDefaultInstance creates a blank instance object, where the Rust struct is serialized,
 *  and deserialized into a usable JS object.
 */
import { invoke } from '@tauri-apps/api/core'

import { announceChange } from '@/features/plus-windows/window-sync'

export type ModrinthCredentials = {
	session: string
	expires: string
	user_id: string
	active: boolean
}

export type ModrinthAuthFlow = 'sign-in' | 'sign-up'

export type ModrinthSessionValidationResult = 'valid' | 'invalid' | 'unknown'

export async function login(
	flow: ModrinthAuthFlow = 'sign-in',
	addAccount = false,
): Promise<ModrinthCredentials> {
	const credentials = await invoke<ModrinthCredentials>('plugin:mr-auth|modrinth_login', {
		flow,
		addAccount,
	})
	await announceChange('accounts')
	return credentials
}

export async function logout(): Promise<void> {
	await invoke('plugin:mr-auth|logout')
	await announceChange('accounts')
}

export async function get(): Promise<ModrinthCredentials | null> {
	return await invoke('plugin:mr-auth|get')
}

export async function getAll(): Promise<ModrinthCredentials[]> {
	return await invoke('plugin:mr-auth|get_all')
}

export async function setActive(userId: string): Promise<void> {
	await invoke('plugin:mr-auth|set_active', { userId })
	await announceChange('accounts')
}

export async function removeUser(
	userId: string,
	initialSessionValidationFailed = false,
): Promise<void> {
	await invoke('plugin:mr-auth|remove_account', { userId, initialSessionValidationFailed })
	await announceChange('accounts')
}

export async function cancelLogin(): Promise<void> {
	return await invoke('plugin:mr-auth|cancel_modrinth_login')
}

export async function reportSessionValidation(
	result: ModrinthSessionValidationResult,
): Promise<void> {
	return await invoke('plugin:mr-auth|report_session_validation', { result })
}
