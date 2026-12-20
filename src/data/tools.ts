import { CATEGORIES, COMPLEXITY_META, STARTER_PACKS } from './categories';
import { ADDITIONAL_TOOLS } from './toolsAdditions';
import { CORE_TOOLS } from './toolsCore';
import { EXTENDED_TOOLS } from './toolsExtended';
import { OS_BOOT_TOOLS } from './toolsOsBoot';
import type { ITTool } from '../types/toolkit';

export const IT_TOOLS: ITTool[] = [
  ...CORE_TOOLS,
  ...EXTENDED_TOOLS,
  ...ADDITIONAL_TOOLS,
  ...OS_BOOT_TOOLS,
];

export { CATEGORIES, COMPLEXITY_META, STARTER_PACKS };
