import { call, type Metrics, type WeaponSetMode } from "$lib/engine.svelte";

export type ImpactRow = { id: number; name: string; set: number; cost: number; delta: Metrics };
type Params = {
  cut: boolean; depth: number | null; stat: string | null; weaponSet: WeaponSetMode;
  tempest: boolean; path: boolean; rev: number;
};

// A Tempest scan returns every metric. Changing the selected metric only
// re-sorts the collected rows and recolours the tree.
export class ImpactScan {
  rows = $state.raw<ImpactRow[]>([]);
  total = $state(0);
  done = $state(0);
  error = $state("");

  constructor(inputs: () => Params | null) {
    $effect(() => {
      const params = inputs();
      let live = true;
      this.rows = [];
      this.error = "";
      this.total = this.done = 0;
      if (!params) return;

      const run = async () => {
        const ids = await call<number[]>("report_candidates", params);
        if (!live) return;
        this.total = ids.length;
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
      };
      run().catch((e) => { if (live) this.error = String(e); });
      return () => { live = false; };
    });
  }
}
