import type { Component } from 'vue'
import {
  IconActivityHeartbeat, IconApps, IconBrandGithub, IconSparkles, IconChartBar, IconCpu, IconDeviceDesktop, IconDownload, IconHistory,
  IconLanguage, IconLock, IconRobot, IconRocket, IconSettings, IconShieldCheck, IconTerminal2,
} from '@tabler/icons-vue'

/** Tabler icons available to Markdown pages through `<Icon name="…" />` and the home feature cards. */
export const ICONS: Record<string, Component> = {
  activity: IconActivityHeartbeat, apps: IconApps, github: IconBrandGithub, broom: IconSparkles, chart: IconChartBar, cpu: IconCpu,
  desktop: IconDeviceDesktop, download: IconDownload, history: IconHistory, language: IconLanguage, lock: IconLock, robot: IconRobot,
  rocket: IconRocket, settings: IconSettings, shield: IconShieldCheck, terminal: IconTerminal2,
}
