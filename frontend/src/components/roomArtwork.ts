import bathroomImage from "../assets/rooms/bathroom.webp";
import bedroomImage from "../assets/rooms/bedroom.webp";
import kitchenImage from "../assets/rooms/kitchen.webp";
import laundryImage from "../assets/rooms/laundry.webp";
import loungeImage from "../assets/rooms/lounge.webp";
import officeImage from "../assets/rooms/office.webp";

const artworkByRoomName: Record<string, string> = {
  bathroom: bathroomImage,
  bedroom: bedroomImage,
  kitchen: kitchenImage,
  laundry: laundryImage,
  lounge: loungeImage,
  office: officeImage,
};

export function roomArtwork(roomName: string) {
  return artworkByRoomName[roomName.trim().toLowerCase()];
}
