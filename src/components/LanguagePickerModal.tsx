import { Check, Globe } from "lucide-react";
import { useState } from "react";
import type { Language } from "../types";

interface LanguagePickerModalProps {
  initialLanguage: Language;
  onConfirm: (language: Language) => void;
}

const LANGUAGE_OPTIONS: {
  id: Language;
  nativeName: string;
  subtitle: string;
  isDefault?: boolean;
}[] = [
  { id: "pt", nativeName: "Português", subtitle: "Portuguese (Brazil)", isDefault: true },
  { id: "en", nativeName: "English", subtitle: "English" },
  { id: "es", nativeName: "Español", subtitle: "Spanish" },
];

/**
 * First-run language selector shown once when opening the app for the first time.
 * Always presented in English as requested, with Português pre-selected as default.
 */
export function LanguagePickerModal({
  initialLanguage,
  onConfirm,
}: LanguagePickerModalProps) {
  const [selected, setSelected] = useState<Language>(initialLanguage || "pt");

  return (
    <div
      className="modal-backdrop"
      role="dialog"
      aria-modal="true"
      aria-labelledby="lang-modal-title"
    >
      <div className="surface-card lang-modal">
        <div className="lang-modal__head">
          <span className="lang-modal__icon">
            <Globe size={15} />
          </span>
          <div>
            <h2 id="lang-modal-title" className="lang-modal__title">
              Choose your language
            </h2>
            <p className="lang-modal__subtitle">
              You can change this anytime in Settings.
            </p>
          </div>
        </div>

        <div className="lang-modal__list" role="radiogroup" aria-label="Language">
          {LANGUAGE_OPTIONS.map((opt) => {
            const active = selected === opt.id;
            return (
              <button
                key={opt.id}
                type="button"
                role="radio"
                aria-checked={active}
                className={`lang-option ${active ? "is-active" : ""}`}
                onClick={() => setSelected(opt.id)}
              >
                <div className="lang-option__text">
                  <span className="lang-option__name">
                    {opt.nativeName}
                    {opt.isDefault && (
                      <span className="badge-pill badge-pill--subtle">Default</span>
                    )}
                  </span>
                  <span className="lang-option__sub">{opt.subtitle}</span>
                </div>
                <span className={`lang-option__check ${active ? "is-visible" : ""}`}>
                  <Check size={13} />
                </span>
              </button>
            );
          })}
        </div>

        <button
          type="button"
          className="btn-solid btn-solid--full"
          onClick={() => onConfirm(selected)}
        >
          Continue
        </button>
      </div>
    </div>
  );
}
