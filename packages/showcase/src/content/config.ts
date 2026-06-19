import { defineCollection } from 'astro:content';
import { z } from 'astro/zod';

const foundations = defineCollection({
  type: 'content',
  schema: z.object({
    title: z.string(),
    description: z.string(),
    order: z.number().optional(),
  }),
});

export const collections = {
  foundations,
};
