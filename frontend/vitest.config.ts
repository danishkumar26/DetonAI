import { defineConfig } from 'vitest/config'

export default defineConfig({
  test: {
    failOnEmptyTestFiles: false,
    include: ['**/*.{test,spec}.?(c|m)[jt]s?(x)'],
  },
})
