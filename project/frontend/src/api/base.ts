import { HttpClient } from "./client";
import { env } from "../config/env";

export const base_api = new HttpClient(env.apiUrl);