/* SINGLE SOURCE OF TRUTH for every number shown to visitors.
   Prices, capacity, turnaround, claim window, contacts, policy
   placeholders and feature flags live ONLY here.
   Prototype figures are draft examples and are labelled "example"
   in the UI until real data replaces this file. */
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
    state: "example-open",
    slotsOpenExample: 3,
    slotsTotalExample: 5,
    lastSlotsAtOrBelow: 1,
    waitingListCap: null,
    claimWindowHours: 48
  },
  revisionLimit: "1 scope-aligned revision within 7 days of delivery",
  softHoldMinutes: 15,
  fileSizeLimitMb: 10,
  retentionPeriod: "Deleted 30 days after final delivery, or immediately upon request",
  acceptedFormats: [".xlsx", ".csv"],
  contacts: {
    email: "halo@sembery.example",
    whatsappDisplay: "To be announced at launch",
    whatsappLink: "#kontak",
    responseHours: "Within 1 business day (Mon-Sat, 09:00-18:00 WIB)",
    discordNote: "internal"
  },
  flags: {
    showTestimonials: false,
    showSampleResults: false,
    showPublisherStrip: false,
    showResourcesTeaser: false
  }
};
