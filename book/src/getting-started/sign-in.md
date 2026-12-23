# Sign In to Google

kpm reaches Google Artifact Registry as you. It does not have a login of its own, and it never runs `gcloud`. It reads the credentials file that Google's own command writes, so signing in is one `gcloud` command.

## What you need

- **The gcloud CLI.** Install it from [Google's instructions](https://cloud.google.com/sdk/docs/install) if `gcloud --version` does not work.
- **Access to the repository.** Your Google account needs permission to read it; the Artifact Registry Reader role is enough, or Artifact Registry Writer if you will [push](push.md) too. Whoever owns the project grants this.

## Sign in

```console
$ gcloud auth application-default login
```

A browser window opens. Choose your Google account and allow access. When it finishes, gcloud says where it saved the credentials, and kpm will find them there.

You do this once per machine. The credentials are refreshed without your help until they are revoked or expire.

## The login that does not count

`gcloud` has two separate logins, and it is easy to have one without the other:

| Command | Signs in | Used by kpm |
|---|---|---|
| `gcloud auth login` | the `gcloud` command itself | no |
| `gcloud auth application-default login` | programs running as you | **yes** |

So `gcloud artifacts packages list` can work perfectly while kpm still says you are not signed in:

```console
$ gcloud artifacts packages list --repository my-repository --location europe-west2
PACKAGE  CREATE_TIME          UPDATE_TIME          ANNOTATIONS
my-tool  2026-11-17T20:13:34  2026-11-17T20:14:05
$ kpm bin list-remote
Error: no Google credentials found, run `gcloud auth application-default login` or set KPM_GOOGLE_ACCESS_TOKEN
```

The fix is the command in the error message.

## Using a credentials file somewhere else

If the environment variable `GOOGLE_APPLICATION_CREDENTIALS` holds the path of a credentials file, kpm reads that file in place of the default one.

## On a machine with no one to sign in

A CI job or a server cannot open a browser. kpm signs in there without `gcloud`: see [Signing In Without a Person](../reference/machines.md).

## Check it worked

There is nothing to check yet: kpm needs to know which repository to ask before it can use the login. That is the [next page](profile.md), which ends with a command that proves both.
