import { call, type Metrics, type WeaponSetMode } from "$lib/engine.svelte";

export type ImpactRow = { id: number; name: string; set: number; cost: number; delta: Metrics };
type Params = {
  cut: boolean; anoint?: boolean; depth: number | null; stat: string | null; weaponSet: WeaponSetMode;
  tempest: boolean; path: boolean; rev: number; generation?: number;
};

// A Tempest scan returns every metric. Changing the selected metric only
// re-sorts the collected rows and recolours the tree.
export class ImpactScan {
  rows = $state.raw<ImpactRow[]>([]);
  total = $state(0);
  done = $state(0);
  ready = $state(false);
  error = $state("");

  constructor(inputs: () => Params | null) {
    // The whole-tree Megalomaniac scan is independent of path depth and weapon set.
    let anoints: { generation: number; rev: number; total: number; rows: ImpactRow[] } | undefined;
    $effect(() => {
      const params = inputs();
      let live = true;
      this.rows = [];
      this.error = "";
      this.total = this.done = 0;
      this.ready = false;
      if (!params) return;
      if (params.anoint && anoints && anoints.generation === params.generation && anoints.rev === params.rev) {
        this.rows = anoints.rows;
        this.total = this.done = anoints.total;
        this.ready = true;
        return;
      }

      const run = async () => {
        const ids = await call<number[]>("report_candidates", params);
        if (!live) return;
        this.total = ids.length;
        this.ready = true;
        // Short batches let hover and edits run between engine calls.
        const batch = params.tempest ? 4 : 24;
        const collected: ImpactRow[] = [];
        for (let i = 0; live && i < ids.length; i += batch) {
          const part = await call<ImpactRow[]>("report_deltas", { ...params, ids: ids.slice(i, i + batch) });
          if (!live) return;
          collected.push(...part.filter((r) => r.delta));
          const done = Math.min(i + batch, ids.length);
          this.done = done;
          if (done === ids.length || i % (batch * 4) === 0) this.rows = collected.slice();
        }
        if (live && params.anoint && params.generation != null) {
          anoints = { generation: params.generation, rev: params.rev, total: ids.length, rows: collected };
        }
      };
      run().catch((e) => { if (live) this.error = String(e); });
      return () => { live = false; };
    });
  }
}
