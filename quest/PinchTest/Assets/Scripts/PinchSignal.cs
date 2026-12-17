using System.Collections.Generic;
using System.Net.Sockets;
using System.Text;
using UnityEngine;
using UnityEngine.XR.Hands;

/// A tracked index-to-thumb pinch sends one pinch to the Atomic editor.
public class PinchSignal : MonoBehaviour
{
    public string host = "127.0.0.1";
    public int port = 9876;
    public float pinchDistance = 0.02f;
    bool sent;
    readonly List<XRHandSubsystem> hands = new List<XRHandSubsystem>();

    void Update()
    {
        if (sent || !Pinching())
        {
            return;
        }
        sent = true;
        try
        {
            using var client = new TcpClient(host, port);
            var payload = Encoding.UTF8.GetBytes("{\"op\":\"pinch\"}\n");
            client.GetStream().Write(payload, 0, payload.Length);
            Debug.Log("Atomic pinch sent to " + host + ":" + port);
        }
        catch (System.Exception e)
        {
            Debug.LogWarning("Atomic pinch send failed: " + e.Message);
            sent = false;
        }
    }

    bool Pinching()
    {
        SubsystemManager.GetSubsystems(hands);
        foreach (var handSystem in hands)
        {
            if (!handSystem.running)
            {
                continue;
            }
            if (Pinched(handSystem.leftHand) || Pinched(handSystem.rightHand))
            {
                return true;
            }
        }
        return false;
    }

    bool Pinched(XRHand hand)
    {
        if (!hand.isTracked)
        {
            return false;
        }
        var thumb = hand.GetJoint(XRHandJointID.ThumbTip);
        var index = hand.GetJoint(XRHandJointID.IndexTip);
        if (!thumb.TryGetPose(out var thumbPose) || !index.TryGetPose(out var indexPose))
        {
            return false;
        }
        return Vector3.Distance(thumbPose.position, indexPose.position) <= pinchDistance;
    }
}
