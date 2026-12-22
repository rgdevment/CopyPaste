function Stroke({ children }: { children: React.ReactNode }) {
  return (
    <svg viewBox="0 0 24 24" aria-hidden="true">
      {children}
    </svg>
  );
}

export function Gear() {
  return (
    <Stroke>
      <circle cx="12" cy="12" r="3" />
      <path d="M4.6 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9" />
      <path d="M19.4 15a1.65 1.65 0 0 1 1.51-1H21a2 2 0 1 0 0-4h-.09A1.65 1.65 0 0 1 19.4 9" />
      <path d="M9 4.6A1.65 1.65 0 0 0 10 3.09V3a2 2 0 1 1 4 0v.09A1.65 1.65 0 0 0 15 4.6" />
      <path d="M9 19.4a1.65 1.65 0 0 1 1 1.51V21a2 2 0 1 0 4 0v-.09a1.65 1.65 0 0 1 1-1.51" />
    </Stroke>
  );
}

export function Brush() {
  return (
    <Stroke>
      <path d="M12 3a9 9 0 1 0 0 18c1.1 0 1.7-.9 1.4-1.9-.4-1.1.3-2.1 1.5-2.1H17a4 4 0 0 0 4-4c0-5.5-4-10-9-10z" />
      <circle cx="7.5" cy="11" r="1" />
      <circle cx="10.5" cy="7" r="1" />
      <circle cx="15" cy="7.5" r="1" />
    </Stroke>
  );
}

export function Clock() {
  return (
    <Stroke>
      <circle cx="12" cy="12" r="9" />
      <path d="M12 7v5l3 2" />
    </Stroke>
  );
}

export function Vault() {
  return (
    <Stroke>
      <path d="M21 8v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8" />
      <path d="M1 3h22v5H1z" />
      <path d="M10 12h4" />
    </Stroke>
  );
}

export function Info() {
  return (
    <Stroke>
      <circle cx="12" cy="12" r="10" />
      <path d="M12 16v-4M12 8h.01" />
    </Stroke>
  );
}

export function Key() {
  return (
    <Stroke>
      <path d="M21 2l-2 2m-7.6 7.6a5 5 0 1 1-7.1 7.1 5 5 0 0 1 7.1-7.1zm0 0L15.5 7.5m0 0l3 3L22 7l-3-3" />
    </Stroke>
  );
}

export function Code() {
  return (
    <Stroke>
      <path d="M16 18l6-6-6-6M8 6l-6 6 6 6" />
    </Stroke>
  );
}

export function Gift() {
  return (
    <Stroke>
      <path d="M20 12v10H4V12M2 7h20v5H2zM12 22V7" />
      <path d="M12 7H7.5a2.5 2.5 0 0 1 0-5C11 2 12 7 12 7zM12 7h4.5a2.5 2.5 0 0 0 0-5C13 2 12 7 12 7z" />
    </Stroke>
  );
}

export function CloudOff() {
  return (
    <Stroke>
      <path d="M22.6 16.9A5 5 0 0 0 18 10h-1.3A8 8 0 0 0 4 7.4M1 1l22 22M16 16H8a4 4 0 0 1-.6-8" />
    </Stroke>
  );
}

export function Eye() {
  return (
    <Stroke>
      <path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12z" />
      <circle cx="12" cy="12" r="3" />
    </Stroke>
  );
}

export function EyeOff() {
  return (
    <Stroke>
      <path d="M10.6 5.1A10 10 0 0 1 12 5c6.4 0 10 7 10 7a17 17 0 0 1-2.9 3.8M6.6 6.6A17 17 0 0 0 2 12s3.6 7 10 7a9.7 9.7 0 0 0 5.4-1.6M1 1l22 22" />
      <path d="M9.9 9.9a3 3 0 0 0 4.2 4.2" />
    </Stroke>
  );
}

export function Grip() {
  return (
    <Stroke>
      <path d="M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01" />
    </Stroke>
  );
}

export function Up() {
  return (
    <Stroke>
      <path d="M6 15l6-6 6 6" />
    </Stroke>
  );
}

export function Down() {
  return (
    <Stroke>
      <path d="M6 9l6 6 6-6" />
    </Stroke>
  );
}

export function Cross() {
  return (
    <Stroke>
      <path d="M6 6l12 12M18 6L6 18" />
    </Stroke>
  );
}

export function Pencil() {
  return (
    <Stroke>
      <path d="M4 20h4L19 9l-4-4L4 16zM13 7l4 4" />
    </Stroke>
  );
}

export function Funnel() {
  return (
    <Stroke>
      <path d="M3 5h18l-7 8.5V20l-4-2v-4.5z" />
    </Stroke>
  );
}

export function Warn() {
  return (
    <Stroke>
      <path d="M12 3L1.8 20.5h20.4zM12 10v4.5M12 17.5h.01" />
    </Stroke>
  );
}

export function Bin() {
  return (
    <Stroke>
      <path d="M4 7h16M9.5 7V4.5h5V7M6.5 7l.8 12.5h9.4L17.5 7M10 11v5M14 11v5" />
    </Stroke>
  );
}
