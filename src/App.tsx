import { useEffect, useState } from "react";
import { LoginScreen } from "./features/LoginScreen";
import { MainWindow } from "./features/MainWindow";
import { SecondaryWindow } from "./features/SecondaryWindow";
import {
  fetchUiPreferences,
  getWindowParam,
  logoutLocalAccount,
  subscribeUiPreferencesUpdated,
  type LocalAccountSummary,
  type UiPreferences,
} from "./services/tauriBridge";

export function applyUiPreferences(prefs: UiPreferences) {
  const root = document.documentElement;
  root.setAttribute("data-theme", prefs.theme_mode);
  root.setAttribute("data-accent", prefs.accent_variant);
  root.setAttribute("data-glass", prefs.glass_intensity);
  root.setAttribute("data-compact", String(prefs.compact_mode));
  root.setAttribute("data-animations", String(prefs.animations_enabled));
}

export function App() {
  const windowLabel = getWindowParam(window.location.search);
  const [activeAccount, setActiveAccount] = useState<LocalAccountSummary | null>(null);

  useEffect(() => {
    let active = true;
    fetchUiPreferences()
      .then((prefs) => {
        if (active) applyUiPreferences(prefs);
      })
      .catch(() => {});

    let unlisten: (() => void) | undefined;
    subscribeUiPreferencesUpdated((prefs) => {
      if (active) applyUiPreferences(prefs);
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      active = false;
      if (unlisten) unlisten();
    };
  }, []);

  if (windowLabel && windowLabel !== "main") {
    return <SecondaryWindow windowLabel={windowLabel} />;
  }

  if (!activeAccount) {
    return <LoginScreen onAuthenticated={(acc) => setActiveAccount(acc)} />;
  }

  return (
    <MainWindow
      onLogout={() => {
        void logoutLocalAccount().finally(() => setActiveAccount(null));
      }}
    />
  );
}

export default App;
