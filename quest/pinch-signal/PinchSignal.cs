using System.Net.Sockets;
using System.Text;
using UnityEngine;
using UnityEngine.XR;

/// Empty Quest scene: a trigger press sends one pinch to the Atomic editor.
/// Hand-tracked pinch replaces this button when the 3OS agent UI exists.
public class PinchSignal : MonoBehaviour
{
    public string host = "127.0.0.1";
    public int port = 9876;
    bool sent;

    void Update()
    {
        if (sent || !Pressed())
        {
            return;
        }
        sent = true;
        try
        {
            using var client = new TcpClient(host, port);
            var payload = Encoding.UTF8.GetBytes("{\"op\":\"pinch\"}\n");
            client.GetStream().Write(payload, 0, payload.Length);
        }
        catch (System.Exception e)
        {
            Debug.LogWarning("Atomic pinch send failed: " + e.Message);
            sent = false;
        }
    }

    static bool Pressed()
    {
        var right = InputDevices.GetDeviceAtXRNode(XRNode.RightHand);
        var left = InputDevices.GetDeviceAtXRNode(XRNode.LeftHand);
        return Trigger(right) || Trigger(left);
    }

    static bool Trigger(InputDevice device)
    {
        return device.TryGetFeatureValue(CommonUsages.triggerButton, out bool down) && down;
    }
}
