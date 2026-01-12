import { requireAuth } from '@/lib/auth';
import { Button } from '@/components/ui/button';

export default async function BillingPage() {
  await requireAuth();

  const hasStripe = !!process.env.STRIPE_SECRET_KEY;

  return (
    <div>
      <h1 className="text-3xl font-bold mb-8">Billing</h1>

      {!hasStripe ? (
        <div className="p-6 border rounded-lg bg-muted">
          <p className="text-muted-foreground">
            Billing is not currently enabled. Contact support to enable billing features.
          </p>
        </div>
      ) : (
        <div className="space-y-6">
          <div className="p-6 border rounded-lg">
            <h2 className="text-xl font-semibold mb-4">Current Plan</h2>
            <p className="text-muted-foreground">Free Plan</p>
          </div>

          <div className="p-6 border rounded-lg">
            <h2 className="text-xl font-semibold mb-4">Available Plans</h2>
            <div className="grid md:grid-cols-3 gap-4">
              <div className="p-4 border rounded-lg">
                <h3 className="font-semibold">Free</h3>
                <p className="text-2xl font-bold mt-2">$0</p>
                <ul className="mt-4 space-y-2 text-sm">
                  <li>10 backtests/month</li>
                  <li>Basic metrics</li>
                </ul>
              </div>
              <div className="p-4 border rounded-lg">
                <h3 className="font-semibold">Pro</h3>
                <p className="text-2xl font-bold mt-2">$99</p>
                <ul className="mt-4 space-y-2 text-sm">
                  <li>Unlimited backtests</li>
                  <li>Advanced analytics</li>
                  <li>Priority support</li>
                </ul>
                <Button className="mt-4 w-full">Upgrade</Button>
              </div>
              <div className="p-4 border rounded-lg">
                <h3 className="font-semibold">Enterprise</h3>
                <p className="text-2xl font-bold mt-2">Custom</p>
                <ul className="mt-4 space-y-2 text-sm">
                  <li>Everything in Pro</li>
                  <li>Custom integrations</li>
                  <li>Dedicated support</li>
                </ul>
                <Button className="mt-4 w-full" variant="outline">
                  Contact Sales
                </Button>
              </div>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

