import { automationApi } from "./api/automation";
import { accessApi } from "./api/access";
import { camerasApi } from "./api/cameras";
import { coreApi } from "./api/core";
import { energyApi } from "./api/energy";
import { integrationsApi } from "./api/integrations";
import { mediaApi } from "./api/media";
import { networkApi } from "./api/network";

export const api = {
  ...accessApi,
  ...coreApi,
  ...energyApi,
  ...networkApi,
  ...camerasApi,
  ...mediaApi,
  ...integrationsApi,
  ...automationApi,
};
