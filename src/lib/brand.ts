import brand from '../../brand.config.json';

function normalizeRepositoryUrl(value: string | null): string | null {
  return value?.match(/^https:\/\/github\.com\/[\w.-]+\/[\w.-]+\/?$/)?.[0]
    .replace(/\/$/, '') ?? null;
}

export const repositoryUrl = normalizeRepositoryUrl(brand.repositoryUrl);
