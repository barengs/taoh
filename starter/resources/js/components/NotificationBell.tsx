import { useCallback, useEffect, useState } from 'react';
import { toast } from 'react-toastify';

import { useNavigate } from '@/router';
import { apiRequest } from '@/services/api';
import { useRealtimeEvent } from '@/services/realtime';

interface NotificationItem {
    id: number;
    title: string;
    body: string;
    actionUrl: string | null;
    readAt: string | null;
    createdAt: string;
}

interface NotificationsPayload {
    unreadCount: number;
    items: NotificationItem[];
}

export function NotificationBell() {
    const navigate = useNavigate();
    const [open, setOpen] = useState(false);
    const [data, setData] = useState<NotificationsPayload>({ unreadCount: 0, items: [] });

    const load = useCallback(async () => {
        try {
            const payload = await apiRequest<NotificationsPayload>('/api/notifications');
            setData(payload);
        } catch {
            // ignore when unauthenticated
        }
    }, []);

    useEffect(() => {
        void load();
    }, [load]);

    useRealtimeEvent<{ title?: string; body?: string }>('notification.created', (payload) => {
        void load();
        if (payload?.title) {
            toast.info(`${payload.title}${payload.body ? `: ${payload.body}` : ''}`);
        }
    });

    const handleMarkRead = async (item: NotificationItem) => {
        if (!item.readAt) {
            await apiRequest(`/api/notifications/${item.id}/read`, { method: 'POST' });
            void load();
        }
        setOpen(false);
        if (item.actionUrl) {
            navigate(item.actionUrl);
        }
    };

    const handleMarkAll = async () => {
        await apiRequest('/api/notifications/read-all', { method: 'POST' });
        void load();
    };

    return (
        <div className="relative">
            <button
                type="button"
                onClick={() => {
                    setOpen((prev) => !prev);
                    void load();
                }}
                aria-label="Notifikasi"
                className="relative cursor-pointer rounded-sm border border-[#e3e3e0] px-2.5 py-1.5 text-xs hover:border-black dark:border-[#3E3A3A] dark:hover:border-white"
            >
                <span>Notifikasi</span>
                {data.unreadCount > 0 && (
                    <span className="ml-1.5 rounded-full bg-[#DC2626] px-1.5 py-0.5 text-[10px] font-bold text-white">
                        {data.unreadCount}
                    </span>
                )}
            </button>

            {open && (
                <div className="absolute right-0 z-50 mt-2 w-80 overflow-hidden rounded-lg border border-[#e3e3e0] bg-white shadow-lg dark:border-[#3E3A3A] dark:bg-[#161615]">
                    <div className="flex items-center justify-between border-b border-[#e3e3e0] px-3.5 py-2.5 text-xs font-semibold dark:border-[#3E3A3A]">
                        <span>Notifikasi ({data.unreadCount} belum dibaca)</span>
                        {data.unreadCount > 0 && (
                            <button
                                type="button"
                                onClick={() => void handleMarkAll()}
                                className="cursor-pointer text-[11px] font-medium text-[#DC2626] hover:underline"
                            >
                                Tandai semua
                            </button>
                        )}
                    </div>
                    <div className="max-h-72 overflow-y-auto divide-y divide-[#e3e3e0] dark:divide-[#3E3A3A]">
                        {data.items.length === 0 ? (
                            <p className="p-4 text-center text-xs text-[#706f6c]">Belum ada notifikasi.</p>
                        ) : (
                            data.items.map((item) => (
                                <button
                                    key={item.id}
                                    type="button"
                                    onClick={() => void handleMarkRead(item)}
                                    className={`w-full cursor-pointer px-3.5 py-2.5 text-left text-xs transition hover:bg-neutral-50 dark:hover:bg-neutral-900 ${
                                        item.readAt ? 'opacity-70' : 'bg-rose-50/50 dark:bg-rose-950/20'
                                    }`}
                                >
                                    <div className="font-semibold">{item.title}</div>
                                    <p className="mt-0.5 text-[11px] text-[#706f6c] dark:text-[#A1A09A]">{item.body}</p>
                                </button>
                            ))
                        )}
                    </div>
                </div>
            )}
        </div>
    );
}
