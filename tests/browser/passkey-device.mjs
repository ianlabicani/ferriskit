/** Gives the tab a device with a fingerprint reader that always recognises its owner. */
export async function giveDevice(page) {
    await page.send('WebAuthn.enable');
    await page.send('WebAuthn.addVirtualAuthenticator', {
        options: {
            protocol: 'ctap2',
            transport: 'internal',
            hasResidentKey: true,
            hasUserVerification: true,
            isUserVerified: true,
        },
    });
}
