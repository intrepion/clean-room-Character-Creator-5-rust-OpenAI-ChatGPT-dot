import { defineConfig } from '@playwright/test';
const port=Number(process.env.FORMWRIGHT_TEST_PORT??4368);
const base=process.env.FORMWRIGHT_BASE??'/';
export default defineConfig({
  testDir:'tests',
  workers:1,
  timeout:60_000,
  use:{
    baseURL:`http://127.0.0.1:${port}${base}`,
    browserName:'chromium',
    viewport:{width:1200,height:800},
    launchOptions:{
      ...(process.env.FORMWRIGHT_CHROMIUM?{executablePath:process.env.FORMWRIGHT_CHROMIUM}:{}),
      args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--enable-unsafe-webgpu','--disable-dev-shm-usage'],
    },
  },
  webServer:{
    command:`python3 scripts/serve.py ${port}`,
    url:`http://127.0.0.1:${port}${base}`,
    reuseExistingServer:false,
    timeout:30_000,
  },
});
