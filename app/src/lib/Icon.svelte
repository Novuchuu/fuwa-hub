<script lang="ts">
  const paths = {
    add: 'M12 5v14M5 12h14',
    sync: 'M20 11a8 8 0 0 0-14-4L4 10m0-6v6h6m-6 3a8 8 0 0 0 14 4l2-3m0 6v-6h-6',
    open: 'M6 18 18 6M7 6h11v11',
    folder: 'M3 7V5a1 1 0 0 1 1-1h6l3 3h7a1 1 0 0 1 1 1v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z M3 10h18',
    tone: 'M12 3a9 9 0 1 0 0 18 9 9 0 1 0 0-18ZM12 3v18',
    keys: 'M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2ZM6 9h.1m3.9 0h.1m3.9 0h.1m3.9 0h.1M6 12h.1m3.9 0h.1m3.9 0h.1m3.9 0h.1M8 15h8',
    calendar: 'M5 5h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V7q0-2 2-2ZM7 3v4m10-4v4M3 10h18m-14 5h2m4 0h3',
    tasks: 'm3 6 2 2 4-4m3 3h9M3 13l2 2 4-4m3 3h9m-9 6h9',
    close: 'M6 6l12 12M6 18 18 6',
    check: 'm5 12 4 4L19 6',
    trash: 'M3 6h18M9 6V3h6v3M5 6l1 15h12l1-15M10 10v7m4-7v7',
    edit: 'M4 16 16 4q2-2 4 0t0 4L8 20l-5 1 1-5Zm10-10 4 4',
    palette: 'M12 3a9 9 0 1 0 0 18c3 0 0-5 4-5h1a5 5 0 0 0 4-5c0-5-5-8-9-8ZM7 13h.5M9 9h.5m4-1h.5m3 3h.5',
  };
  let { name, size = 18 }: { name: keyof typeof paths; size?: number } = $props();
</script>
<svg aria-hidden="true" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linejoin="round" stroke-linecap="round">
  <path d={paths[name]} />
</svg>
