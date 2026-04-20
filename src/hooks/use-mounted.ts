"use client";

import { useEffect, useState } from "react";

/** Returns true after the first client-side render. Use to avoid SSR/CSR drift. */
export function useMounted() {
  const [mounted, setMounted] = useState(false);
  useEffect(() => setMounted(true), []);
  return mounted;
}
