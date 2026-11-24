import { MainWindow } from "./features/MainWindow";
import { SecondaryWindow } from "./features/SecondaryWindow";
import { getWindowParam } from "./services/tauriBridge";

export function App() {
  const windowLabel = getWindowParam(window.location.search);

  if (windowLabel && windowLabel !== "main") {
    return <SecondaryWindow windowLabel={windowLabel} />;
  }

  return <MainWindow />;
}

export default App;
