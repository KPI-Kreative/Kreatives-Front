# Deploying Kreatives with GitHub Pages

This project has two deployment modes:

- **GitHub Pages (free):** hosts the prebuilt site in `frontend/dist` as static
  files. This is the recommended option for the current marketing site and blog.
- **Axum server:** runs the `kreatives_server` Rust binary and is required for
  Axum-only endpoints such as `/health` and `/api/*`.

GitHub Pages cannot run the Rust server. The current blog data is static JSON,
so the Pages deployment serves it directly from `/data/json/blog-posts.json`.

## One-time GitHub setup

1. Commit and push the files under `frontend/dist`, together with the workflow
   in `.github/workflows/deploy-pages.yml`.
2. Open the repository on GitHub.
3. Go to **Settings > Pages**.
4. Set **Source** to **GitHub Actions**.
5. Push to `main`, or run **Deploy to GitHub Pages** from the Actions tab.
6. Wait for the workflow to finish, then open the URL shown on its deployment.

The workflow packages:

- HTML from `frontend/dist`
- Images, fonts, icons, and JavaScript from `public`
- CSS from `style`
- Blog and other static data from `data`

It also turns pages such as `products.html` into
`products/index.html`, so links such as `/products` work on GitHub Pages.

## Connect a CanHost domain

After the first deployment:

1. In **Settings > Pages**, enter the purchased domain in **Custom domain**
   and save it.
2. If GitHub shows a verification step, follow that verification instruction.
3. In the CanHost DNS manager, configure:

   - The apex/root domain (for example `example.com`): four `A` records with
     the GitHub Pages IP addresses displayed in GitHub's custom-domain
     documentation.
   - `www`: a `CNAME` record pointing to your GitHub Pages hostname:
     `<github-username>.github.io`.

   Remove any conflicting `A`, `AAAA`, or `CNAME` records for the names above.
4. Back in GitHub Pages, enable **Enforce HTTPS** after the certificate is
   available. DNS propagation and certificate provisioning can take time.
5. Test both the root domain and `www`.

Do not upload the files to CanHost hosting separately. Keep CanHost as the DNS
provider and let GitHub Pages host the website. The free GitHub Pages plan is
sufficient for this static version.

## Updating the website

1. Update the files in `frontend/dist`, `public`, `style`, or `data`.
2. Test locally with the Axum server.
3. Commit the changes and push them to `main`.
4. GitHub Actions automatically republishes the site.

## Deployment limitations

GitHub Pages does not provide:

- A running Rust process
- The `/health` endpoint
- Axum `/api/*` endpoints
- A database or private server-side processing

If those features become necessary, deploy `kreatives_server` to a container
or server host instead, then point the domain at that host. GitHub Actions can
still be used to build and release the server.
