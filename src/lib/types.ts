export type Profile = { id: string; name: string };

export type Browser = {
  id: string;
  name: string;
  engine: "chromium" | "gecko" | "dia" | "plain";
  supports_private: boolean;
  profiles: Profile[];
};

export type Target = { browser: string; profile: string | null; private: boolean };

export type Rule = { domain: string; target: Target };
