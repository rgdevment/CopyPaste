// vite reads the arguments of import.meta.glob at build time, so a mutated literal there does not parse
export const strykerPlugins = [
  {
    kind: "Ignore",
    name: "vite-glob",
    value: {
      shouldIgnore(path) {
        const callee = path.isCallExpression() ? path.node.callee : null;
        if (callee?.object?.type === "MetaProperty" && callee.property?.name === "glob") {
          return "vite reads import.meta.glob at build time";
        }
        return undefined;
      },
    },
  },
];
