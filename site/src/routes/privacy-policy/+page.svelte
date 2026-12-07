<script lang="ts">
	import { getLocale } from '$lib/paraglide/runtime';
	import { getContent } from '$lib/content';
	import LegalDoc from '$lib/components/LegalDoc.svelte';

	const page = $derived(getContent(getLocale()).legalPrivacy);
</script>

<LegalDoc {page} />
