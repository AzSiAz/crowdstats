# crowdstats Helm chart

This chart deploys the Crowdstats dashboard and points the container image to GitHub Container Registry by default.

## Package and push to GHCR (OCI)

```bash
helm package helm/crowdstats
helm registry login ghcr.io -u <USER> -p <TOKEN>
helm push crowdstats-0.1.0.tgz oci://ghcr.io/<OWNER>/<REPO>
```

Then install:

```bash
helm install crowdstats oci://ghcr.io/<OWNER>/<REPO> \
  --version 0.1.0 \
  --set lapi.url="http://crowdsec:8080/v1" \
  --set lapi.tokenSecret.name=<your-secret>
```
