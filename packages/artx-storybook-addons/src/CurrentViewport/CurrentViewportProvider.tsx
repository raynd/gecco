import type { ReactNode } from 'react';
import { createContext, useContext, useEffect, useRef, useState } from 'react';
import type { CurrentViewportSnapshot, ManifestViewport } from './types.js';
import { getCurrentViewportName } from './types.js';

interface CurrentViewportProviderProps {
  viewports: ManifestViewport[];
  onChange?: (snapshot: CurrentViewportSnapshot) => void;
  children: ReactNode;
}

const CurrentViewportContext = createContext<CurrentViewportSnapshot | undefined>(undefined);
const CurrentViewportNameContext = createContext<string | undefined>(undefined);

export function CurrentViewportProvider({
  viewports,
  onChange,
  children,
}: CurrentViewportProviderProps) {
  const [snapshot, setSnapshot] = useState<CurrentViewportSnapshot>({
    width: 0,
    height: 0,
  });
  const [viewportName, setViewportName] = useState<string>();
  const onChangeRef = useRef(onChange);

  useEffect(() => {
    onChangeRef.current = onChange;
  }, [onChange]);

  useEffect(() => {
    let resizeFrame: number | undefined;
    let previous: CurrentViewportSnapshot | undefined;

    const measure = () => {
      const width = window.innerWidth;
      const next = {
        name: getCurrentViewportName(viewports, width),
        width,
        height: window.innerHeight,
      };

      if (
        previous &&
        previous.name === next.name &&
        previous.width === next.width &&
        previous.height === next.height
      ) {
        return;
      }

      if (previous?.name !== next.name) setViewportName(next.name);
      previous = next;
      setSnapshot(next);
      onChangeRef.current?.(next);
    };

    const scheduleMeasure = () => {
      if (resizeFrame !== undefined) return;

      resizeFrame = window.requestAnimationFrame(() => {
        resizeFrame = undefined;
        measure();
      });
    };

    measure();
    window.addEventListener('resize', scheduleMeasure);

    return () => {
      window.removeEventListener('resize', scheduleMeasure);
      if (resizeFrame !== undefined) window.cancelAnimationFrame(resizeFrame);
    };
  }, [viewports]);

  return (
    <CurrentViewportNameContext.Provider value={viewportName}>
      <CurrentViewportContext.Provider value={snapshot}>{children}</CurrentViewportContext.Provider>
    </CurrentViewportNameContext.Provider>
  );
}

export function useCurrentViewport(): CurrentViewportSnapshot | undefined {
  return useContext(CurrentViewportContext);
}

export function useCurrentViewportName(): string | undefined {
  return useContext(CurrentViewportNameContext);
}
