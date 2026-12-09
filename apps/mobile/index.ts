import { registerRootComponent } from 'expo';

import App from './App';

// registerRootComponent calls AppRegistry.registerComponent('main', () => App);
// It also ensures that whether you load the app in Expo Go or in a native build,
// the environment is set up appropriately
// Web only: ?chest and ?world open the model previews instead of the app (see src/avatar3d).
if (typeof location !== 'undefined' && location.search.includes('chest')) {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  registerRootComponent(require('./src/avatar3d/ChestPreview').ChestPreview);
} else if (typeof location !== 'undefined' && location.search.includes('world')) {
  // eslint-disable-next-line @typescript-eslint/no-require-imports
  registerRootComponent(require('./src/avatar3d/WorldPreview').WorldPreview);
} else {
  registerRootComponent(App);
}
