export interface AgencyAsset {
  code: string;
  shortName: string;
  fullName: string;
  logo: string;
}

export const AGENCY_ASSETS: Record<string, AgencyAsset> = {
  KEJAKSAAN: {
    code: "KEJAKSAAN",
    shortName: "Kejaksaan RI",
    fullName: "Kejaksaan Republik Indonesia",
    logo: "/assets/agencies/kejaksaan.png",
  },
  KEMENTAN: {
    code: "KEMENTAN",
    shortName: "Kementan",
    fullName: "Kementerian Pertanian RI",
    logo: "/assets/agencies/kementan.svg",
  },
  BGN: {
    code: "BGN",
    shortName: "BGN",
    fullName: "Badan Gizi Nasional",
    logo: "/assets/agencies/bgn.png",
  },
  KEMDIKTISAINTEK: {
    code: "KEMDIKTISAINTEK",
    shortName: "Kemdiktisaintek",
    fullName: "Kementerian Pendidikan Tinggi, Sains, dan Teknologi",
    logo: "/assets/agencies/kemdiktisaintek-logo.svg",
  },
  KEMLU: {
    code: "KEMLU",
    shortName: "Kemlu RI",
    fullName: "Kementerian Luar Negeri RI",
    logo: "/assets/agencies/kemlu.png",
  },
};

export const PORTAL_SEALS = {
  sscasn: { label: "SSCASN BKN", logo: "/assets/agencies/sscasn.png" },
  bkn: { label: "Badan Kepegawaian Negara", logo: "/assets/agencies/bkn-alt.png" },
  kemenpanrb: { label: "KemenPANRB", logo: "/assets/agencies/kemenpanrb.svg" },
};

export function getAgencyLogo(code: string): string | null {
  return AGENCY_ASSETS[code.toUpperCase()]?.logo ?? null;
}
