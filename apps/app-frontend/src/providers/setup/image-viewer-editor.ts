import {
	type ImageViewerEditorData,
	type ImageViewerEditorSource,
	provideImageViewerEditor,
} from '@modrinth/ui'
import { readFile } from '@tauri-apps/plugin-fs'
import { fetch as tauriFetch } from '@tauri-apps/plugin-http'

export function setupImageViewerEditorProvider() {
	provideImageViewerEditor({
		async loadEditorData(source: ImageViewerEditorSource): Promise<ImageViewerEditorData> {
			// Image servers that don't allow the webview's own fetch, such as CurseForge's.
			if (source.path.startsWith('https://')) {
				const response = await tauriFetch(source.path)
				if (!response.ok) throw new Error(`Could not load image: ${response.status}`)
				return { source: await response.blob() }
			}
			return {
				source: new Blob([await readFile(source.path)], { type: 'image/png' }),
			}
		},
	})
}
