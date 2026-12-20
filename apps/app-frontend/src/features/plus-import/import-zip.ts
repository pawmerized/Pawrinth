import type ModpackInstall from '@/features/plus-curseforge/modpack-install.vue'
import type { InstallJobSnapshot } from '@/helpers/install'
import { plus_zip_import_instance, plus_zip_inspect } from '@/helpers/plus'

type ConfirmUnknownMods = (
	start: () => Promise<InstallJobSnapshot | void>,
	fileName: string,
	mods: string[],
) => void

export function isZip(path: string): boolean {
	return path.toLowerCase().endsWith('.zip')
}

/**
 * Imports a CurseForge modpack or an exported instance from a `.zip`. Mods inside the file
 * itself are confirmed first, like the ones in an unknown `.mrpack`. Resolves `false` for a
 * Modrinth modpack, which installs the way any `.mrpack` does.
 */
export async function importZip(
	path: string,
	installer: InstanceType<typeof ModpackInstall> | null,
	options: {
		confirm: ConfirmUnknownMods
		started: (job: InstallJobSnapshot) => Promise<unknown>
		onError: (error: unknown) => void
	},
): Promise<boolean> {
	const { kind, bundled_mods: mods } = await plus_zip_inspect(path)
	if (kind === 'modrinth_pack') return false

	const fileName = path.split(/[\\/]/).pop() ?? path
	const start = async () => {
		try {
			const job =
				kind === 'instance'
					? await plus_zip_import_instance(path)
					: await installer?.installFile(path, fileName)
			if (job) await options.started(job)
			return job ?? undefined
		} catch (error) {
			options.onError(error)
		}
	}
	if (mods.length > 0) options.confirm(start, fileName, mods)
	else await start()
	return true
}
