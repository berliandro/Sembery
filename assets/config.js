/* SINGLE SOURCE OF TRUTH for every number shown to visitors.
   Prices, capacity, turnaround, claim window, contacts, policy
   placeholders and feature flags live ONLY here (docs/SITE-SPEC.md
   section 6). Prototype figures are draft examples and are labelled
   "example" in the UI until real data replaces this file. */
window.SEMBERY_CONFIG = {
  exampleLabel: { en: "example", id: "contoh" },
  currency: "Rp",
  packages: {
    basic:    { nameEn: "Basic",    nameId: "Basic",    priceIdr: 1000000 },
    advanced: { nameEn: "Advanced", nameId: "Advanced", priceIdr: 1500000 }
  },
  addons: {
    interpretationIdr: 500000,
    expressPercent: 25
  },
  turnaround: {
    standardDays: 5,
    standardDaysBasis: "OPEN: working days or calendar days not yet decided",
    expressDays: null
  },
  capacity: {
    /* state: "example-open" is a labelled prototype example, NOT live
       data. Replace with the real slot source before orders open. */
    state: "example-open",
    slotsOpenExample: 3,
    slotsTotalExample: 5,
    lastSlotsAtOrBelow: 1,
    waitingListCap: null,
    claimWindowHours: 48
  },
  revisionLimit: null,
  softHoldMinutes: 15,
  fileSizeLimitMb: 10,
  retentionPeriod: "{{RETENTION_PERIOD}}",
  acceptedFormats: [".xlsx", ".csv"],
  contacts: {
    email: "halo@sembery.example",
    whatsappDisplay: "{{WHATSAPP_NUMBER}}",
    whatsappLink: "#kontak",
    responseHours: "{{RESPONSE_HOURS}}",
    discordNote: "internal"
  },
  flags: {
    showTestimonials: false,
    showSampleResults: false,
    showPublisherStrip: false,
    showResourcesTeaser: false
  }
};
