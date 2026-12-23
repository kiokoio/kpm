# Signing In Without a Person

A CI job or a server has no one to open a browser, so `gcloud auth application-default login` is not an option there. kpm has three other ways to get its access to the registry, and needs no `gcloud` for any of them.

## Where kpm looks

kpm uses the first of these that applies:

| Order | Source | Meant for |
|---|---|---|
| 1 | An access token in the environment variable `KPM_GOOGLE_ACCESS_TOKEN` | anything that already has a token |
| 2 | The credentials file of a signed-in user | your own machine |
| 3 | The credentials file of a workload identity federation | CI jobs outside Google Cloud |
| 4 | The metadata server | machines on Google Cloud |

The credentials file is the one `GOOGLE_APPLICATION_CREDENTIALS` names, or the default one `gcloud` writes. Which of 2 and 3 it is depends on the `type` inside it.

Whichever source is used, the identity behind it needs permission to read the repository; the Artifact Registry Reader role is enough. To [push](../getting-started/push.md), it needs Artifact Registry Writer.

## On Google Cloud

A virtual machine or a container on Google Cloud runs as a service account, and kpm asks the machine's metadata server for that account's token. There is nothing to set up on the machine:

```console
$ kpm bin pull-version my-tool v0.1.2
```

This is only tried when there is no credentials file, so a file always wins. The metadata server is always reached directly, never through a proxy set in the environment. When it answers that it is busy, kpm asks again a couple of times before giving up.

## In a CI job, with workload identity federation

With [workload identity federation](https://cloud.google.com/iam/docs/workload-identity-federation), a CI job proves who it is with a token from its CI system, and Google exchanges that for an access token. No key is stored anywhere.

The job's login step writes a credentials file of type `external_account` and sets `GOOGLE_APPLICATION_CREDENTIALS` to it. kpm reads the file and makes the exchange itself. On GitHub Actions:

```yaml
permissions:
  contents: read
  id-token: write

steps:
  - uses: google-github-actions/auth@v3
    with:
      workload_identity_provider: projects/123456789/locations/global/workloadIdentityPools/my-pool/providers/my-provider
      service_account: my-reader@my-project.iam.gserviceaccount.com

  - run: kpm bin pull-version my-tool v0.1.2
```

kpm follows a file whose `credential_source` is a URL, which is what a CI system's login step writes. Every URL in the file has to be `https`, and the two the tokens are sent to have to be Google's own (`sts.googleapis.com` and `iamcredentials.googleapis.com`, or a regional form of them): a file that names another host is refused, so a file from somewhere you do not trust cannot send your job's tokens elsewhere. A file that takes the token from somewhere else (a file on disk, a program, another cloud) is not supported; give kpm a token instead, as below.

## With a token you already have

Set `KPM_GOOGLE_ACCESS_TOKEN` to an access token and kpm uses it as it is. It wins over every other source:

```console
$ KPM_GOOGLE_ACCESS_TOKEN="$(gcloud auth print-access-token)" kpm bin list-remote
my-tool
```

This is the way in for anything kpm cannot sign in from by itself. kpm does not renew the token: when it expires (after an hour, for most), set a new one.

## What is not supported

Service account key files (`type` `service_account`). Use one of the sources above, or get a token from the key with Google's tools and pass it in `KPM_GOOGLE_ACCESS_TOKEN`.
