import { registerRootComponent } from 'expo';

import App from './App';
import { previewRoot } from './src/preview/route';

// registerRootComponent calls AppRegistry.registerComponent('main', () => App);
// It also ensures that whether you load the app in Expo Go or in a native build,
// the environment is set up appropriately
// On the web, /avatar-preview starts the 3D avatar preview instead of the app.
registerRootComponent(previewRoot() ?? App);
