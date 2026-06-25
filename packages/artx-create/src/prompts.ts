import * as p from '@clack/prompts';
import type { ProjectDetection, ProjectMode } from './detector.js';

/**
 * Template options available for project scaffolding
 */
export type TemplateType = 'default' | 'minimal' | 'default-json' | 'minimal-json' | 'none';

/**
 * Options collected from user prompts
 */
export interface ProjectOptions {
  projectName: string;
  template: TemplateType;
  tokenPrefix: string;
  mode: ProjectMode;
}

export interface PromptContext {
  detection: ProjectDetection;
}

/**
 * Valid template types for project scaffolding
 */
export const VALID_TEMPLATES: readonly TemplateType[] = [
  'default',
  'minimal',
  'default-json',
  'minimal-json',
  'none',
] as const;

/**
 * Validates that a project name follows the required format:
 * - lowercase letters, numbers, and hyphens only
 * - must start with a letter
 * - no spaces or special characters
 */
export function validateProjectName(value: string): string | undefined {
  if (!value || value.trim().length === 0) {
    return 'Project name is required';
  }

  const trimmed = value.trim();

  if (trimmed.includes(' ')) {
    return 'Project name cannot contain spaces. Use hyphens instead.';
  }

  if (!/^[a-z]/.test(trimmed)) {
    return 'Project name must start with a lowercase letter';
  }

  if (!/^[a-z][a-z0-9-]*$/.test(trimmed)) {
    return 'Project name can only contain lowercase letters, numbers, and hyphens';
  }

  if (trimmed.length > 214) {
    return 'Project name is too long (max 214 characters)';
  }

  return undefined;
}

/**
 * Validates the token prefix format:
 * - lowercase letters and hyphens only
 * - must start with a letter
 */
export function validateTokenPrefix(value: string): string | undefined {
  if (!value || value.trim().length === 0) {
    return 'Token prefix is required';
  }

  const trimmed = value.trim();

  if (!/^[a-z]/.test(trimmed)) {
    return 'Token prefix must start with a lowercase letter';
  }

  if (!/^[a-z][a-z0-9-]*$/.test(trimmed)) {
    return 'Token prefix can only contain lowercase letters, numbers, and hyphens';
  }

  return undefined;
}

/**
 * Prompts the user for a project name
 */
export async function getProjectNamePrompt(): Promise<string | symbol> {
  return p.text({
    message: 'What is your project name?',
    placeholder: 'my-design-system',
    validate: validateProjectName,
  });
}

/**
 * Prompts the user to select standalone or integrate mode
 */
export async function getModePrompt(detection: ProjectDetection): Promise<ProjectMode | symbol> {
  return p.select({
    message: 'How should Artx be set up?',
    options: [
      {
        value: 'standalone',
        label: 'Standalone',
        hint: 'Create a new project folder',
      },
      {
        value: 'integrate',
        label: 'Integrate',
        hint: detection.hasPackageJson
          ? `Add Artx to the existing project (${detection.framework})`
          : 'Set up in the current project directory',
      },
    ],
    initialValue: detection.suggestedMode,
  });
}

/**
 * Prompts the user to select a template
 */
export async function getTemplatePrompt(): Promise<string | symbol> {
  return p.select({
    message: 'Which template would you like to use?',
    options: [
      {
        value: 'default',
        label: 'Default',
        hint: 'Full-featured setup with typography, scales, and breakpoints',
      },
      {
        value: 'minimal',
        label: 'Minimal',
        hint: 'Lightweight starter with basic tokens',
      },
      {
        value: 'default-json',
        label: 'Default (JSON)',
        hint: 'Full-featured setup with DTCG JSON token files',
      },
      {
        value: 'minimal-json',
        label: 'Minimal (JSON)',
        hint: 'Lightweight JSON starter with basic tokens',
      },
      {
        value: 'none',
        label: 'No template',
        hint: 'Bring your own token source and only scaffold config/scripts',
      },
    ],
    initialValue: 'default',
  });
}

/**
 * Prompts the user for a token prefix
 */
export async function getTokenPrefixPrompt(): Promise<string | symbol> {
  return p.text({
    message: 'What prefix should be used for CSS custom properties?',
    placeholder: 'ds',
    initialValue: 'ds',
    validate: validateTokenPrefix,
  });
}
