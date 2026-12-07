<script lang="ts">
	import type { CommandRow } from '$lib/content/types';
	import * as m from '$lib/paraglide/messages';

	let { rows }: { rows: CommandRow[] } = $props();
</script>

<div class="table-wrap">
	<table class="commands">
		<thead>
			<tr>
				<th scope="col">{m.table_command()}</th>
				<th scope="col">{m.table_where()}</th>
				<th scope="col">{m.table_effect()}</th>
			</tr>
		</thead>
		<tbody>
			{#each rows as row (row.command)}
				<tr>
					<td><code>{row.command}</code></td>
					<td>{row.where}</td>
					<td>{row.effect}</td>
				</tr>
			{/each}
		</tbody>
	</table>
</div>
