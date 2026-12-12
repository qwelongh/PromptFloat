export default function Logo({ size = 28 }: { size?: number }) {
  return (
    <svg width={size} height={size} viewBox="0 0 48 48" fill="none" aria-hidden="true">
      <defs>
        <linearGradient id="pf-logo-g" x1="8" y1="6" x2="41" y2="43" gradientUnits="userSpaceOnUse">
          <stop stopColor="#7dd3fc" />
          <stop offset="0.55" stopColor="#818cf8" />
          <stop offset="1" stopColor="#c084fc" />
        </linearGradient>
      </defs>
      <rect x="5.5" y="5.5" width="37" height="37" rx="11" fill="url(#pf-logo-g)" opacity="0.14" />
      <rect x="6.25" y="6.25" width="35.5" height="35.5" rx="10.25" stroke="url(#pf-logo-g)" strokeWidth="1.5" />
      <path d="M16 31V17h8.2c4.1 0 6.8 2.2 6.8 5.7 0 3.6-2.8 5.9-7 5.9h-3.4V31H16Z" fill="url(#pf-logo-g)" />
      <path d="M20.6 24.7h3.3c1.8 0 2.9-.8 2.9-2.1 0-1.4-1.1-2.1-2.9-2.1h-3.3v4.2Z" fill="#0b0e14" />
    </svg>
  );
}