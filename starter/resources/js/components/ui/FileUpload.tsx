import { useEffect, useState, type ChangeEvent } from 'react';

import { apiRequest } from '@/services/api';
import { useAppDispatch } from '@/store/hooks';
import { pushToast } from '@/store/slices/toastSlice';

export interface UploadedFileRecord {
    name: string;
    path: string;
    size: number;
    contentType: string | null;
}

export function FileUpload() {
    const dispatch = useAppDispatch();
    const [files, setFiles] = useState<UploadedFileRecord[]>([]);
    const [uploading, setUploading] = useState(false);

    useEffect(() => {
        void apiRequest<UploadedFileRecord[]>('/api/uploads')
            .then(setFiles)
            .catch(() => {});
    }, []);

    const handleFileChange = async (event: ChangeEvent<HTMLInputElement>) => {
        const selected = event.target.files?.[0];
        if (!selected) {
            return;
        }
        setUploading(true);
        try {
            const formData = new FormData();
            formData.append('file', selected);
            const saved = await apiRequest<UploadedFileRecord>('/api/uploads', {
                method: 'POST',
                body: formData,
            });
            setFiles((prev) => [saved, ...prev]);
            dispatch(pushToast({ message: `Berhasil mengunggah ${saved.name}.`, tone: 'success' }));
        } catch (error) {
            const message = error instanceof Error ? error.message : 'Gagal mengunggah file.';
            dispatch(pushToast({ message, tone: 'error' }));
        } finally {
            setUploading(false);
            event.target.value = '';
        }
    };

    const handleDelete = async (name: string) => {
        await apiRequest(`/api/uploads/${encodeURIComponent(name)}`, { method: 'DELETE' });
        setFiles((prev) => prev.filter((item) => item.name !== name));
        dispatch(pushToast({ message: `File ${name} dihapus.`, tone: 'info' }));
    };

    return (
        <div className="space-y-4">
            <label className="flex cursor-pointer flex-col items-center justify-center rounded-md border border-dashed border-[#d4d4d0] bg-[#FDFDFC] px-4 py-6 text-center text-xs transition-colors hover:border-[#DC2626] dark:border-[#3E3A3A] dark:bg-[#1C1C1A]">
                <span className="font-medium text-[#1b1b18] dark:text-[#EDEDEC]">
                    {uploading ? 'Mengunggah...' : 'Klik untuk memilih file (maks. 5 MB)'}
                </span>
                <span className="mt-1 text-[#706f6c] dark:text-[#A1A09A]">
                    Disimpan aman di <code>storage/app/uploads/&lt;user_id&gt;</code>
                </span>
                <input type="file" onChange={(e) => void handleFileChange(e)} disabled={uploading} className="hidden" />
            </label>

            {files.length > 0 && (
                <ul className="divide-y divide-[#e3e3e0] text-xs dark:divide-[#3E3A3A]">
                    {files.map((item) => (
                        <li key={item.name} className="flex items-center justify-between py-2">
                            <span className="truncate font-mono">
                                {item.name} <span className="text-[#706f6c]">({Math.ceil(item.size / 1024)} KB)</span>
                            </span>
                            <button
                                type="button"
                                onClick={() => void handleDelete(item.name)}
                                className="cursor-pointer text-red-600 hover:underline"
                            >
                                Hapus
                            </button>
                        </li>
                    ))}
                </ul>
            )}
        </div>
    );
}
