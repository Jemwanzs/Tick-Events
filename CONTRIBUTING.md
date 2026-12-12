# Contributing

This is a private SyncScore Limited repository. Contributions come from authorized team members and assistants.

## Before you start

- Check that the work is in the approved phase: [PROJECT_STATUS](docs/10-project-governance/PROJECT_STATUS.md).
- Find the requirement ID in [PRODUCT_REQUIREMENTS](docs/01-product/PRODUCT_REQUIREMENTS.md). If there isn't one, raise it before building.
- Read the [engineering standards](docs/07-development/ENGINEERING_STANDARDS.md).

## Making a change

1. Branch from `main`, named as described in the [Git workflow](docs/07-development/GIT_WORKFLOW.md).
2. Keep the change to one concern.
3. Add or update tests and documentation in the same change.
4. Run all local checks. The commands are in the [README](README.md#run-it-locally).
5. Open a pull request that names the requirement IDs, says what was tested and lists what was not.

A change merges when it meets the [definition of done](docs/07-development/DEFINITION_OF_DONE.md).

## Reporting bugs

Use the [bug register](docs/08-quality-assurance/BUG_REGISTER.md) format. Report security problems through [SECURITY.md](SECURITY.md), not a public or shared channel.
