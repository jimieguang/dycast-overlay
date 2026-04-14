import './assets/main.css';

import { createApp } from 'vue';
import VueVirtualScroller from 'vue-virtual-scroller';
import 'vue-virtual-scroller/dist/vue-virtual-scroller.css';

import OverlayView from './views/OverlayView.vue';

const app = createApp(OverlayView);

app.use(VueVirtualScroller);

app.mount('#overlay-app');
