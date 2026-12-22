import React, { useEffect } from 'react';
import { CheckCircle2, XCircle } from 'lucide-react';

export interface ActionFeedbackState {
  type: 'success' | 'cancel';
  title: string;
  subtitle?: string;
}

const BURST_ANGLES = [0, 45, 90, 135, 180, 225, 270, 315];

export const ActionFeedbackOverlay: React.FC<{
  feedback: ActionFeedbackState | null;
  onClose: () => void;
  durationMs?: number;
}> = ({ feedback, onClose, durationMs = 1700 }) => {
  useEffect(() => {
    if (!feedback) return;
    const t = window.setTimeout(onClose, durationMs);
    return () => window.clearTimeout(t);
  }, [feedback, onClose, durationMs]);

  if (!feedback) return null;

  const isSuccess = feedback.type === 'success';

  return (
    <div
      role="status"
      aria-live="assertive"
      onClick={onClose}
      className="fixed inset-0 z-50 flex items-center justify-center bg-black/35 backdrop-blur-[2px] animate-exag-fade cursor-pointer p-4"
    >
      <div
        className={`relative w-full max-w-xs rounded-2xl border p-6 text-center shadow-2xl ${
          isSuccess
            ? 'bg-white dark:bg-stone-900 border-emerald-200 dark:border-emerald-800 animate-exag-pop'
            : 'bg-white dark:bg-stone-900 border-red-200 dark:border-red-800 animate-exag-shake'
        }`}
      >
        <div className="relative mx-auto mb-3 flex h-20 w-20 items-center justify-center">
          {/* Expanding ring ripple */}
          <span
            className={`absolute inset-0 rounded-full animate-exag-ring ${
              isSuccess ? 'bg-emerald-500/30' : 'bg-red-500/30'
            }`}
          />

          {/* Celebratory burst particles on success */}
          {isSuccess &&
            BURST_ANGLES.map((deg) => (
              <span
                key={deg}
                style={{ '--burst-angle': `${deg}deg` } as React.CSSProperties}
                className="absolute h-2.5 w-2.5 rounded-full bg-amber-400 animate-exag-burst"
              />
            ))}

          {/* Main exaggerated icon */}
          <div
            className={`relative flex h-16 w-16 items-center justify-center rounded-full shadow-lg animate-exag-icon ${
              isSuccess
                ? 'bg-emerald-500 text-white'
                : 'bg-red-500 text-white'
            }`}
          >
            {isSuccess ? (
              <CheckCircle2 className="h-9 w-9 stroke-[2.5]" />
            ) : (
              <XCircle className="h-9 w-9 stroke-[2.5]" />
            )}
          </div>
        </div>

        <h3
          className={`text-lg font-extrabold tracking-tight ${
            isSuccess
              ? 'text-emerald-700 dark:text-emerald-400'
              : 'text-red-700 dark:text-red-400'
          }`}
        >
          {feedback.title}
        </h3>
        {feedback.subtitle && (
          <p className="mt-1 text-xs font-medium text-stone-600 dark:text-stone-300">
            {feedback.subtitle}
          </p>
        )}
        <p className="mt-3 text-[10px] text-stone-400">Ketuk untuk menutup</p>
      </div>
    </div>
  );
};
