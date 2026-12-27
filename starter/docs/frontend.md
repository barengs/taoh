# Frontend: React, Redux, Tailwind & Vite Plus

- [Introduction](#introduction)
- [Root HTML shell and Vite helpers](#root-html-shell-and-vite-helpers)
- [Application entry point and SPA routing](#application-entry-point-and-spa-routing)
- [State management with Redux Toolkit](#state-management-with-redux-toolkit)
    - [Store and typed hooks](#store-and-typed-hooks)
    - [Creating a domain slice and async thunk](#creating-a-domain-slice-and-async-thunk)
- [Typed API client](#typed-api-client)
- [Default UI packages: TanStack Table & React Toastify](#default-ui-packages-tanstack-table-react-toastify)
- [Styling with Tailwind CSS v4](#styling-with-tailwind-css-v4)
- [Vite Plus tooling](#vite-plus-tooling)
- [Next steps](#next-steps)

<a name="introduction"></a>
## Introduction

Frontend Taoh memakai stack TypeScript end-to-end tanpa konfigurasi berlapis:

- **React 19** (`StrictMode`, `createRoot`)
- **Redux Toolkit (`@reduxjs/toolkit`) & `react-redux`** untuk state global & sinkronisasi API
- **TypeScript 5.9** (`strict: true`, path alias `@/*` → `resources/js/*`)
- **Tailwind CSS v4** (`@tailwindcss/vite`, konfigurasi CSS-first di `resources/css/app.css`)
- **TanStack Table (`@tanstack/react-table`)** sebagai engine default komponen `<DataTable />` (sorting, pencarian, paginasi)
- **React Toastify (`react-toastify`)** sebagai paket notifikasi toast default (`<ToastContainer />` & `toast`)
- **Vite Plus (`vp`)** untuk HMR super cepat, lint type-aware, formatting, dan production build

<a name="root-html-shell-and-vite-helpers"></a>
## Root HTML shell and Vite helpers

Template root di `resources/views/app.html` dirender oleh `handlers::spa::show`:

```html
<!DOCTYPE html>
<html lang="en">
    <head>
        <meta charset="utf-8">
        <meta name="viewport" content="width=device-width, initial-scale=1">
        {{ head() }}
        {{ vite_react_refresh() }}
        {{ vite("resources/js/app.tsx") }}
    </head>
    <body class="antialiased">
        <div id="root"></div>
        <script>
            window.__APP_BOOTSTRAP__ = {{ bootstrap|js }};
        </script>
    </body>
</html>
```

| Helper Template | Fungsi |
|---|---|
| `{{ head() }}` | Merender `<title>`, meta tag, dan Open Graph yang dikonfigurasi dari backend |
| `{{ vite_react_refresh() }}` | Mengaktifkan React Fast Refresh saat `vp dev` berjalan |
| `{{ vite("resources/js/app.tsx") }}` | Memuat script & stylesheet dari dev server atau `public/build/manifest.json` di produksi |
| `{{ bootstrap|js }}` | Menyerialisasi payload awal Rust ke JavaScript secara aman (escaped) |

<a name="application-entry-point-and-spa-routing"></a>
## Application entry point and SPA routing

- `resources/js/app.tsx` memasang `<Provider store={store}><AppShell /></Provider>` ke `#root` dan mendengarkan event dev `taoh:restarted` untuk me-refresh bootstrap state.
- `resources/js/components/AppShell.tsx` mengelola navigasi History API (`pushState`/`popstate`), sinkronisasi `document.title`, rute utama halaman, rute yang didaftarkan oleh [frontend plugins](plugins.md#frontend-plugins), dan fallback halaman `Error` (`404`).

<a name="state-management-with-redux-toolkit"></a>
## State management with Redux Toolkit

<a name="store-and-typed-hooks"></a>
### Store and typed hooks

Seluruh state terpusat di `resources/js/store/index.ts`. Selalu gunakan typed hooks dari `resources/js/store/hooks.ts`:

```ts
import { useAppDispatch, useAppSelector } from '@/store/hooks';
```

<a name="creating-a-domain-slice-and-async-thunk"></a>
### Creating a domain slice and async thunk

```ts
// resources/js/store/slices/coursesSlice.ts
import { createAsyncThunk, createSlice } from '@reduxjs/toolkit';

import { apiRequest } from '@/services/api';

export interface Course {
    id: number;
    code: string;
    title: string;
}

interface CoursesState {
    items: Course[];
    status: 'idle' | 'loading' | 'succeeded' | 'failed';
    error: string | null;
}

const initialState: CoursesState = {
    items: [],
    status: 'idle',
    error: null,
};

export const fetchCourses = createAsyncThunk<Course[]>('courses/fetchAll', async () =>
    apiRequest<Course[]>('/api/courses'),
);

const coursesSlice = createSlice({
    name: 'courses',
    initialState,
    reducers: {},
    extraReducers: (builder) => {
        builder
            .addCase(fetchCourses.pending, (state) => {
                state.status = 'loading';
                state.error = null;
            })
            .addCase(fetchCourses.fulfilled, (state, action) => {
                state.items = action.payload;
                state.status = 'succeeded';
            })
            .addCase(fetchCourses.rejected, (state, action) => {
                state.status = 'failed';
                state.error = action.error.message ?? 'Gagal memuat data.';
            });
    },
});

export default coursesSlice.reducer;
```

Daftarkan reducer baru pada `configureStore({ reducer: { app: appReducer, courses: coursesReducer } })` di `resources/js/store/index.ts`.

<a name="typed-api-client"></a>
## Typed API client

Gunakan `apiRequest<T>` dari `resources/js/services/api.ts`:

```ts
import { ApiError, apiRequest } from '@/services/api';

try {
    const created = await apiRequest<Course>('/api/courses', {
        method: 'POST',
        body: JSON.stringify({ code: 'MTK-101', title: 'Matematika' }),
    });
} catch (err) {
    if (err instanceof ApiError && err.status === 422) {
        console.error('Validation errors:', err.payload);
    }
}
```

<a name="default-ui-packages-tanstack-table-react-toastify"></a>
## Default UI packages: TanStack Table & React Toastify

Starterkit menyertakan dua paket UI default yang sudah terintegrasi di `resources/js/components/ui/`:

### Data Table (`@tanstack/react-table`)

Komponen `<DataTable />` di `resources/js/components/ui/DataTable.tsx` dibangun di atas `@tanstack/react-table` dan menyediakan sorting kolom, pencarian global opsional, serta paginasi client-side bawaan:

```tsx
import { DataTable, type DataTableColumnDef } from '@/components/ui/DataTable';

const columns: DataTableColumnDef<Course>[] = [
    { accessorKey: 'code', header: 'Kode' },
    { accessorKey: 'title', header: 'Judul' },
];

<DataTable
    data={courses}
    columns={columns}
    searchable
    searchPlaceholder="Cari mata kuliah..."
    pageSize={10}
/>;
```

### Toast Notifications (`react-toastify`)

`<ToastContainer />` dari `resources/js/components/ui/ToastContainer.tsx` sudah terpasang secara global di `AppShell.tsx`. Panggil `toast` langsung dari komponen atau handler mana pun:

```ts
import { toast } from 'react-toastify';

toast.success('Data berhasil disimpan.');
toast.error('Gagal menyimpan data.');
toast.info('Sinkronisasi selesai.');
```

### Development Bug Inspector (`DevErrorBoundary` & `DevErrorOverlay`)

Pada mode development (`taoh dev` / `import.meta.env.DEV`), Taoh otomatis menyajikan bug secara terstruktur tanpa *white screen*:

- **`DevErrorBoundary`** (`resources/js/components/DevErrorBoundary.tsx`) menangkap crash render React dan menampilkan pesan error, potongan baris kode TypeScript/JSX yang bermasalah, stack trace (`APP` vs `VENDOR`), component stack, serta tombol salin Markdown. Di produksi, otomatis menampilkan halaman 500 yang aman.
- **`DevErrorOverlay`** (`resources/js/components/DevErrorOverlay.tsx`) menangkap error API `5xx` (termasuk detail **SQL & Database Error** + saran perbaikan + baris kode Rust dari backend saat `APP_DEBUG=true`) serta runtime error JS / unhandled promise rejection dalam modal inspektor interaktif.

<a name="styling-with-tailwind-css-v4"></a>
## Styling with Tailwind CSS v4

Definisikan token desain langsung di `resources/css/app.css` melalui blok `@theme`:

```css
@import 'tailwindcss';

@source '../js';

@theme {
    --font-sans: 'Instrument Sans', ui-sans-serif, system-ui, sans-serif;
    --color-brand: #1b1b18;
}
```

<a name="vite-plus-tooling"></a>
## Vite Plus tooling

```shell
npm run dev:vite      # Dev server + HMR
npm run types:check   # TypeScript strict check
npm run check         # Lint & format check (denyWarnings: true)
npm run check:fix     # Perbaikan otomatis
npm run build         # Production bundle ke public/build/
```

<a name="next-steps"></a>
## Next steps

- [Plugin Development](plugins.md)
- [Console, Queues, Scheduler & Events](digging-deeper.md)
