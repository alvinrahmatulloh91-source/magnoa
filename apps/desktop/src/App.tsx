import { useEffect, useRef } from "react";
import { Shell } from "./layouts/Shell";
import { useBrowserStore } from "./stores/browserStore";

export default function App() {
  const init = useBrowserStore((s) => s.init);
  const started = useRef(false);

  useEffect(() => {
    if (started.current) return;
    started.current = true;
    void init();
  }, [init]);

  return <Shell />;
}
